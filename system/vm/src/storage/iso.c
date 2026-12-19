#include "storage/failure.h"
#include "storage/storage.h"

#include <errno.h>
#include <fcntl.h>
#include <stdbool.h>
#include <stdio.h>
#include <stdlib.h>
#include <string.h>
#include <sys/sendfile.h>
#include <sys/stat.h>
#include <unistd.h>

enum
{
  CHUNK = 1 << 20
};

enum comparison
{
  COMPARISON_SAME,
  COMPARISON_DIFFERENT,
  COMPARISON_FAILED
};

struct transfer
{
  const char* source;
  struct path resolved;
  struct path* copy;
  int fd;
};

static struct storage_status open_source_(struct transfer* transfer)
{
  const struct site reading = {.code = STORAGE_FAILED,
                               .step = "read",
                               .path = transfer->source};
  if (!realpath(transfer->source, transfer->resolved.text))
    return storage_fail(reading);
  transfer->fd = open(transfer->resolved.text, O_RDONLY | O_CLOEXEC);
  struct stat status;
  if (transfer->fd < 0 || fstat(transfer->fd, &status))
    return storage_fail(reading);
  if (!S_ISREG(status.st_mode))
    return storage_fail(
        (struct site){.code = STORAGE_NOT_FILE, .path = transfer->source});
  return (struct storage_status){.code = STORAGE_OK};
}

static struct storage_status destination_(struct transfer* transfer)
{
  struct storage_status status = storage_root(ROOT_ISO, transfer->copy);
  if (status.code == STORAGE_OK)
    status = storage_make(transfer->copy);
  if (status.code != STORAGE_OK)
    return status;
  const char* slash = strrchr(transfer->resolved.text, '/');
  return storage_join(transfer->copy, slash + 1);
}

static bool read_exactly_(int fd, char* buffer, size_t length, off_t offset)
{
  size_t done = 0;
  while (done < length) {
    const ssize_t count =
        pread(fd, buffer + done, length - done, offset + (off_t)done);
    if (count < 0 && errno == EINTR)
      continue;
    if (count <= 0) {
      errno = count < 0 ? errno : EIO;
      return false;
    }
    done += (size_t)count;
  }
  return true;
}

static enum comparison compare_(int left, int right)
{
  struct stat first;
  struct stat second;
  if (fstat(left, &first) || fstat(right, &second))
    return COMPARISON_FAILED;
  if (first.st_size != second.st_size)
    return COMPARISON_DIFFERENT;
  char* buffers = malloc(2 * (size_t)CHUNK);
  if (!buffers)
    return COMPARISON_FAILED;
  enum comparison comparison = COMPARISON_SAME;
  for (off_t offset = 0; offset < first.st_size; offset += CHUNK) {
    const off_t rest = first.st_size - offset;
    const size_t length = rest < CHUNK ? (size_t)rest : CHUNK;
    if (!read_exactly_(left, buffers, length, offset) ||
        !read_exactly_(right, buffers + CHUNK, length, offset))
    {
      comparison = COMPARISON_FAILED;
      break;
    }
    if (memcmp(buffers, buffers + CHUNK, length)) {
      comparison = COMPARISON_DIFFERENT;
      break;
    }
  }
  free(buffers);
  return comparison;
}

// copy_file_range clones extents on btrfs and xfs. the kernel refuses it
// between different filesystem types, where sendfile still works.
static bool copy_(int source, int target)
{
  struct stat status;
  if (fstat(source, &status))
    return false;
  bool across = false;
  for (off_t done = 0; done < status.st_size;) {
    const size_t rest = (size_t)(status.st_size - done);
    const ssize_t count =
        across ? sendfile(target, source, NULL, rest)
               : copy_file_range(source, NULL, target, NULL, rest, 0);
    if (count < 0 && errno == EXDEV && !across) {
      across = true;
      continue;
    }
    if (count < 0 && errno == EINTR)
      continue;
    if (count <= 0) {
      errno = count < 0 ? errno : EIO;
      return false;
    }
    done += count;
  }
  return true;
}

// the copy is written as an unnamed file and linked into place once
// complete, so a failed copy never leaves a truncated ISO behind.
static struct storage_status publish_(const struct transfer* transfer)
{
  const struct site copying = {.code = STORAGE_FAILED,
                               .step = "copy",
                               .path = transfer->copy->text};
  struct path directory = *transfer->copy;
  *strrchr(directory.text, '/') = '\0';
  const int target =
      open(directory.text, O_TMPFILE | O_WRONLY | O_CLOEXEC, 0444);
  if (target < 0)
    return storage_fail(copying);
  char* handle = NULL;
  const bool published = asprintf(&handle, "/proc/self/fd/%d", target) >= 0 &&
                         copy_(transfer->fd, target) &&
                         !linkat(AT_FDCWD, handle, AT_FDCWD,
                                 transfer->copy->text, AT_SYMLINK_FOLLOW);
  const struct storage_status status =
      published ? (struct storage_status){.code = STORAGE_OK}
                : storage_fail(copying);
  free(handle);
  close(target);
  return status;
}

static struct storage_status place_(const struct transfer* transfer)
{
  const char* copy = transfer->copy->text;
  if (!strcmp(transfer->resolved.text, copy))
    return (struct storage_status){.code = STORAGE_OK};
  const int existing = open(copy, O_RDONLY | O_CLOEXEC);
  if (existing < 0 && errno == ENOENT)
    return publish_(transfer);
  const struct site reading = {.code = STORAGE_FAILED,
                               .step = "read",
                               .path = copy};
  if (existing < 0)
    return storage_fail(reading);
  const enum comparison comparison = compare_(transfer->fd, existing);
  const struct storage_status failed = storage_fail(reading);
  close(existing);
  switch (comparison) {
    case COMPARISON_SAME:
      return (struct storage_status){.code = STORAGE_OK};
    case COMPARISON_DIFFERENT:
      return storage_fail(
          (struct site){.code = STORAGE_CONFLICT, .path = copy});
    case COMPARISON_FAILED:
      return failed;
  }
  return failed;
}

struct storage_status storage_import(const char* source, struct path* copy)
{
  struct transfer transfer = {.source = source, .copy = copy, .fd = -1};
  struct storage_status status = open_source_(&transfer);
  if (status.code == STORAGE_OK)
    status = destination_(&transfer);
  if (status.code == STORAGE_OK)
    status = place_(&transfer);
  if (transfer.fd >= 0)
    close(transfer.fd);
  return status;
}
