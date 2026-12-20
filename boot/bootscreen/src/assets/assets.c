#include "assets.h"

#include "../fs.h"

#include <errno.h>
#include <fcntl.h>
#include <stdio.h>
#include <stdlib.h>
#include <string.h>
#include <sys/stat.h>
#include <unistd.h>

struct shape
{
  const char* name;
  uint32_t width;
  uint32_t height;
};

static const struct shape SHAPES[] = {
    {"refind/background.png", RENDER_WIDTH, RENDER_HEIGHT},
    {"refind/icons/osyx.png", 324, 324},
    {"refind/selection-big.png", 364, 364},
    {"refind/selection-small.png", 96, 96},
    {"refind/icons/func_firmware.png", 72, 72},
    {"refind/icons/func_reset.png", 72, 72},
    {"refind/icons/func_shutdown.png", 72, 72},
    {"plymouth/background.png", RENDER_WIDTH, RENDER_HEIGHT},
};

_Static_assert(sizeof SHAPES / sizeof *SHAPES + RENDER_FRAMES == ASSETS_COUNT,
               "every rendered image has a slot");

static void layout_(struct bundle* bundle)
{
  const size_t fixed = sizeof SHAPES / sizeof *SHAPES;
  for (size_t index = 0; index < ASSETS_COUNT; ++index) {
    struct image* image = &bundle->images[index];
    *image = (struct image){.width = 90, .height = 90};
    if (index < fixed) {
      snprintf(image->name, sizeof image->name, "%s", SHAPES[index].name);
      image->width = SHAPES[index].width;
      image->height = SHAPES[index].height;
      continue;
    }
    snprintf(image->name, sizeof image->name, "plymouth/spinner-%zu.png",
             index - fixed);
  }
}

static struct status fill_(int fd, struct buffer buffer)
{
  size_t offset = 0;
  while (offset < buffer.size) {
    const ssize_t count = read(fd, buffer.data + offset, buffer.size - offset);
    if (count < 0 && errno == EINTR) {
      continue;
    }
    if (count <= 0) {
      return status_errno("read", count < 0 ? errno : EIO);
    }
    offset += (size_t)count;
  }
  unsigned char extra;
  if (read(fd, &extra, 1) != 0) {
    return status_errno("read", EFBIG);
  }
  return status_ok();
}

static struct status measure_(int fd, size_t* size)
{
  struct stat info;
  if (fstat(fd, &info) != 0) {
    return status_errno("fstat", errno);
  }
  if (info.st_size <= 0 || (size_t)info.st_size > ASSETS_IMAGE_MAX) {
    return status_errno("size", EFBIG);
  }
  *size = (size_t)info.st_size;
  return status_ok();
}

static struct status write_(int fd, struct span bytes)
{
  size_t offset = 0;
  while (offset < bytes.size) {
    const ssize_t count = write(fd, bytes.data + offset, bytes.size - offset);
    if (count < 0 && errno == EINTR) {
      continue;
    }
    if (count <= 0) {
      return status_errno("write", count < 0 ? errno : EIO);
    }
    offset += (size_t)count;
  }
  if (fsync(fd) != 0) {
    return status_errno("fsync", errno);
  }
  return status_ok();
}

struct status assets_open(struct bundle* bundle)
{
  layout_(bundle);
  bundle->used = 0;
  bundle->bytes = malloc(ASSETS_BUNDLE_MAX);
  if (bundle->bytes == NULL) {
    return status_errno("image bundle", ENOMEM);
  }
  return status_ok();
}

void assets_close(struct bundle* bundle)
{
  free(bundle->bytes);
}

struct span assets_bytes(const struct bundle* bundle, size_t index)
{
  const struct image* image = &bundle->images[index];
  return (struct span){bundle->bytes + image->offset, image->size};
}

bool assets_equal(const struct bundle* left, const struct bundle* right)
{
  for (size_t index = 0; index < ASSETS_COUNT; ++index) {
    const struct span a = assets_bytes(left, index);
    const struct span b = assets_bytes(right, index);
    if (a.size != b.size || memcmp(a.data, b.data, a.size) != 0) {
      return false;
    }
  }
  return true;
}

struct status assets_read(struct bundle* bundle, struct source source)
{
  const int fd = open(source.path, O_RDONLY | O_CLOEXEC);
  if (fd < 0) {
    return status_errno(source.path, errno);
  }
  size_t size = 0;
  struct status status = measure_(fd, &size);
  if (status.code == STATUS_OK && size > ASSETS_BUNDLE_MAX - bundle->used) {
    status = status_errno("size", EFBIG);
  }
  if (status.code == STATUS_OK) {
    status = fill_(fd, (struct buffer){bundle->bytes + bundle->used, size});
  }
  close(fd);
  if (status.code != STATUS_OK) {
    snprintf(status.subject, sizeof status.subject, "%s", source.path);
    return status;
  }
  bundle->images[source.index].offset = bundle->used;
  bundle->images[source.index].size = size;
  bundle->used += size;
  return assets_check(bundle, source.index);
}

struct status assets_load(struct bundle* bundle, const char* root)
{
  for (size_t index = 0; index < ASSETS_COUNT; ++index) {
    struct path path;
    struct status status =
        fs_join((struct join){root, bundle->images[index].name}, &path);
    if (status.code == STATUS_OK) {
      status = assets_read(bundle, (struct source){index, path.text});
    }
    if (status.code != STATUS_OK) {
      return status;
    }
  }
  return status_ok();
}

#define TEMPORARY ".bootscreen-XXXXXX"

struct status assets_store(const char* path, struct span bytes)
{
  struct path temporary;
  const int length =
      snprintf(temporary.text, sizeof temporary.text, "%s", path);
  char* slash = strrchr(temporary.text, '/');
  if (length < 0 ||
      (size_t)length >= sizeof temporary.text - sizeof TEMPORARY ||
      slash == NULL)
  {
    return status_errno(path, ENAMETOOLONG);
  }
  memcpy(slash + 1, TEMPORARY, sizeof TEMPORARY);
  const int fd = mkstemp(temporary.text);
  if (fd < 0) {
    return status_errno(path, errno);
  }
  struct status status = write_(fd, bytes);
  // FAT on the ESP has no permission bits to set
  if (status.code == STATUS_OK && strncmp(path, "/boot/efi/", 10) != 0 &&
      fchmod(fd, 0644) != 0)
  {
    status = status_errno("fchmod", errno);
  }
  close(fd);
  if (status.code == STATUS_OK && rename(temporary.text, path) != 0) {
    status = status_errno("rename", errno);
  }
  if (status.code != STATUS_OK) {
    unlink(temporary.text);
    snprintf(status.subject, sizeof status.subject, "%s", path);
  }
  return status;
}
