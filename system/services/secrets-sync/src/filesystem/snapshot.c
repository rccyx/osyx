#include "filesystem.h"

#include <errno.h>
#include <fcntl.h>
#include <linux/openat2.h>
#include <string.h>
#include <sys/mman.h>
#include <sys/stat.h>
#include <sys/syscall.h>
#include <unistd.h>

int memory_file(void)
{
  return memfd_create("secrets-sync", MFD_CLOEXEC);
}

static bool copy_bytes_(int from, int to)
{
  unsigned char buffer[65536];
  for (;;) {
    ssize_t count = read(from, buffer, sizeof(buffer));
    if (count < 0 && errno == EINTR)
      continue;
    if (count <= 0)
      return count == 0;
    size_t offset = 0;
    while (offset < (size_t)count) {
      ssize_t n = write(to, buffer + offset, (size_t)count - offset);
      if (n < 0 && errno == EINTR)
        continue;
      if (n <= 0)
        return false;
      offset += (size_t)n;
    }
  }
}

static bool source_unchanged_(int source, const struct stat* before)
{
  struct stat after;
  if (fstat(source, &after) < 0)
    return false;
  if (before->st_size == after.st_size &&
      before->st_mtim.tv_sec == after.st_mtim.tv_sec &&
      before->st_mtim.tv_nsec == after.st_mtim.tv_nsec &&
      before->st_ctim.tv_sec == after.st_ctim.tv_sec &&
      before->st_ctim.tv_nsec == after.st_ctim.tv_nsec)
    return true;
  errno = EAGAIN;
  return false;
}

static int capture_snapshot_(int source)
{
  struct stat before;
  if (fstat(source, &before) < 0)
    return -1;
  if (!S_ISREG(before.st_mode)) {
    errno = EINVAL;
    return -1;
  }
  int fd = memory_file();
  if (fd < 0)
    return -1;
  if (copy_bytes_(source, fd) && source_unchanged_(source, &before) &&
      lseek(fd, 0, SEEK_SET) >= 0)
    return fd;
  int saved = errno;
  close(fd);
  errno = saved;
  return -1;
}

int snapshot(int root, const char* path)
{
  if (!allowed_path(path)) {
    errno = EINVAL;
    return -1;
  }
  const struct open_how how = {
      .flags = O_RDONLY | O_NOFOLLOW | O_NONBLOCK | O_CLOEXEC,
      .resolve = RESOLVE_BENEATH | RESOLVE_NO_SYMLINKS | RESOLVE_NO_MAGICLINKS};
  int source = (int)syscall(SYS_openat2, root, path, &how, sizeof(how));
  if (source < 0)
    return -1;
  int fd = capture_snapshot_(source);
  int saved = errno;
  close(source);
  errno = saved;
  return fd;
}
