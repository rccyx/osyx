#include "card/picture.h"

#include <errno.h>
#include <fcntl.h>
#include <inttypes.h>
#include <stdio.h>
#include <stdlib.h>
#include <unistd.h>

enum
{
  MAX_SIDE = 512
};

static bool side_(int32_t side)
{
  return side >= 1 && side <= MAX_SIDE;
}

static bool complete_(const struct pixels* p)
{
  const int32_t row = p->width * p->channels;
  if (p->stride < row)
    return false;
  // the last row can come without its padding
  const uint64_t needed =
      (uint64_t)p->stride * (uint64_t)(p->height - 1) + (uint64_t)row;
  return p->size >= needed && p->size <= (uint64_t)p->stride * MAX_SIDE;
}

bool pixels_valid(const struct pixels* p)
{
  if (!p->bytes || p->bits != 8 || p->channels != (p->alpha ? 4 : 3))
    return false;
  return side_(p->width) && side_(p->height) && complete_(p);
}

static int write_(int fd, const struct pixels* pixels)
{
  const char* bytes = pixels->bytes;
  size_t left = pixels->size;
  while (left) {
    const ssize_t wrote = write(fd, bytes, left);
    if (wrote < 0 && errno == EINTR)
      continue;
    if (wrote < 0)
      return -errno;
    bytes += wrote;
    left -= (size_t)wrote;
  }
  return 0;
}

static int write_file_(const char* path, const struct pixels* pixels)
{
  const int fd =
      open(path, O_WRONLY | O_CREAT | O_TRUNC | O_NOFOLLOW | O_CLOEXEC, 0600);
  if (fd < 0)
    return -errno;
  int rc = write_(fd, pixels);
  if (close(fd) < 0 && rc >= 0)
    rc = -errno;
  return rc;
}

int picture_save(struct picture* picture, struct picture_source source)
{
  const struct pixels* pixels = source.pixels;
  char* path = NULL;
  if (asprintf(&path, "%s/%" PRIu32, source.directory, source.id) < 0)
    return -ENOMEM;
  const int rc = write_file_(path, pixels);
  if (rc < 0) {
    unlink(path);
    free(path);
    return rc;
  }
  *picture = (struct picture){.path = path,
                              .width = pixels->width,
                              .height = pixels->height,
                              .stride = pixels->stride,
                              .alpha = pixels->alpha};
  return 0;
}

void picture_drop(struct picture* picture)
{
  if (!picture->path)
    return;
  unlink(picture->path);
  free(picture->path);
  picture->path = NULL;
}
