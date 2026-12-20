#include "fs.h"

#include <errno.h>
#include <fcntl.h>
#include <ftw.h>
#include <stdbool.h>
#include <stdio.h>
#include <string.h>
#include <sys/stat.h>
#include <unistd.h>

#define INSTALLED "/usr/local/share/bootscreen"

static int remove_(const char* path, const struct stat* stat, int type,
                   struct FTW* walk)
{
  (void)stat;
  (void)type;
  (void)walk;
  return remove(path);
}

static struct status mkdir_(const char* directory)
{
  struct stat info;
  if (mkdir(directory, 0755) == 0) {
    return status_ok();
  }
  if (errno == EEXIST && stat(directory, &info) == 0 && S_ISDIR(info.st_mode)) {
    return status_ok();
  }
  return status_errno(directory, errno);
}

static struct status read_all_(int fd, struct text* text)
{
  for (;;) {
    const size_t room = sizeof text->bytes - text->length - 1;
    if (room == 0) {
      return status_errno("text file", EFBIG);
    }
    const ssize_t count = read(fd, text->bytes + text->length, room);
    if (count < 0 && errno == EINTR) {
      continue;
    }
    if (count < 0) {
      return status_errno("text file", errno);
    }
    if (count == 0) {
      text->bytes[text->length] = '\0';
      return status_ok();
    }
    text->length += (size_t)count;
  }
}

struct status fs_join(struct join join, struct path* path)
{
  const int length = snprintf(path->text, sizeof path->text, "%s/%s",
                              join.directory, join.name);
  if (length < 0 || (size_t)length >= sizeof path->text) {
    return status_errno(join.name, ENAMETOOLONG);
  }
  return status_ok();
}

struct status fs_create(const char* directory)
{
  struct path partial;
  const int length =
      snprintf(partial.text, sizeof partial.text, "%s", directory);
  if (length < 0 || (size_t)length >= sizeof partial.text) {
    return status_errno(directory, ENAMETOOLONG);
  }
  for (char* slash = strchr(partial.text + 1, '/'); slash != NULL;
       slash = strchr(slash + 1, '/'))
  {
    *slash = '\0';
    const struct status made = mkdir_(partial.text);
    *slash = '/';
    if (made.code != STATUS_OK) {
      return made;
    }
  }
  return mkdir_(partial.text);
}

struct status fs_remove(const char* path)
{
  if (nftw(path, remove_, 16, FTW_DEPTH | FTW_PHYS) != 0 && errno != ENOENT) {
    return status_errno(path, errno);
  }
  return status_ok();
}

struct status fs_read(const char* path, struct text* text)
{
  const int fd = open(path, O_RDONLY | O_CLOEXEC);
  if (fd < 0) {
    return status_errno(path, errno);
  }
  text->length = 0;
  struct status status = read_all_(fd, text);
  close(fd);
  if (status.code != STATUS_OK) {
    snprintf(status.subject, sizeof status.subject, "%s", path);
  }
  return status;
}

// only the copy package/boot installs reads the shared files, every build
// reads the checkout CMake baked in
static struct status installed_(bool* installed)
{
  struct path executable;
  const ssize_t length =
      readlink("/proc/self/exe", executable.text, sizeof executable.text - 1);
  if (length < 0) {
    return status_errno("/proc/self/exe", errno);
  }
  executable.text[length] = '\0';
  *installed = strcmp(executable.text, "/usr/local/bin/bootscreen") == 0;
  return status_ok();
}

struct status fs_resource(const char* relative, struct path* path)
{
  bool installed = false;
  const struct status found = installed_(&installed);
  if (found.code != STATUS_OK) {
    return found;
  }
  return fs_join(
      (struct join){installed ? INSTALLED : BOOTSCREEN_SOURCE, relative}, path);
}

struct status fs_logo(struct path* path)
{
  bool installed = false;
  const struct status found = installed_(&installed);
  if (found.code != STATUS_OK) {
    return found;
  }
  const char* logo =
      installed ? INSTALLED "/assets/icons/osyx.png" : BOOTSCREEN_LOGO;
  const int length = snprintf(path->text, sizeof path->text, "%s", logo);
  if (length < 0 || (size_t)length >= sizeof path->text) {
    return status_errno(logo, ENAMETOOLONG);
  }
  return status_ok();
}
