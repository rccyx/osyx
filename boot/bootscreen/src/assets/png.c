#include "assets.h"

#include <errno.h> // IWYU pragma: keep
#include <stdlib.h>
#include <string.h>
#include <zlib.h>

// the exact PNG32 output of magick: RGBA, 8 bits, no interlace, and only the
// chunks magick writes after -strip
static const unsigned char HEADER[16] = {137, 80, 78, 71, 13,  10,  26,  10,
                                         0,   0,  0,  13, 'I', 'H', 'D', 'R'};
static const unsigned char RGBA[5] = {8, 6, 0, 0, 0};

struct chunk
{
  size_t offset;
  uint32_t length;
  char kind[5];
};

static uint32_t number_(const unsigned char* bytes)
{
  return (uint32_t)bytes[0] << 24 | (uint32_t)bytes[1] << 16 |
         (uint32_t)bytes[2] << 8 | (uint32_t)bytes[3];
}

static struct status invalid_(const struct image* image)
{
  return status_fail((struct cause){STATUS_PNG, image->name});
}

// reads the chunk at chunk->offset and checks its bounds, CRC and position
static bool chunk_(struct span file, struct chunk* chunk)
{
  const size_t offset = chunk->offset;
  if (file.size - offset < 12) {
    return false;
  }
  chunk->length = number_(file.data + offset);
  if (chunk->length > file.size - offset - 12) {
    return false;
  }
  memcpy(chunk->kind, file.data + offset + 4, 4);
  chunk->kind[4] = '\0';
  const uint32_t checksum = number_(file.data + offset + 8 + chunk->length);
  const bool header = strcmp(chunk->kind, "IHDR") == 0;
  return crc32(0, file.data + offset + 4, chunk->length + 4) == checksum &&
         (offset == 8) == header;
}

static struct status pixels_(const struct image* image, struct span compressed)
{
  const size_t stride = (size_t)image->width * 4 + 1;
  const size_t expected = stride * image->height;
  unsigned char* pixels = malloc(expected + 1);
  if (pixels == NULL) {
    return status_errno(image->name, ENOMEM);
  }
  uLongf length = (uLongf)(expected + 1);
  uLong source = (uLong)compressed.size;
  bool valid = uncompress2(pixels, &length, compressed.data, &source) == Z_OK &&
               length == expected && source == compressed.size;
  for (size_t offset = 0; valid && offset < expected; offset += stride) {
    valid = pixels[offset] <= 4;
  }
  free(pixels);
  return valid ? status_ok() : invalid_(image);
}

static bool allowed_(const struct chunk* chunk)
{
  return strcmp(chunk->kind, "IHDR") == 0 ||
         (strcmp(chunk->kind, "orNT") == 0 && chunk->length == 1);
}

static struct status walk_(const struct image* image, struct span file)
{
  unsigned char* compressed = malloc(file.size);
  if (compressed == NULL) {
    return status_errno(image->name, ENOMEM);
  }
  size_t used = 0;
  struct status status = invalid_(image);
  struct chunk chunk = {.offset = 8};
  while (chunk_(file, &chunk)) {
    const unsigned char* payload = file.data + chunk.offset + 8;
    chunk.offset += (size_t)chunk.length + 12;
    if (strcmp(chunk.kind, "IDAT") == 0) {
      memcpy(compressed + used, payload, chunk.length);
      used += chunk.length;
      continue;
    }
    if (strcmp(chunk.kind, "IEND") == 0) {
      if (chunk.length == 0 && chunk.offset == file.size) {
        status = pixels_(image, (struct span){compressed, used});
      }
      break;
    }
    if (!allowed_(&chunk)) {
      break;
    }
  }
  free(compressed);
  return status;
}

struct status assets_check(const struct bundle* bundle, size_t index)
{
  const struct image* image = &bundle->images[index];
  const struct span file = assets_bytes(bundle, index);
  if (file.size < 45 || memcmp(file.data, HEADER, sizeof HEADER) != 0 ||
      number_(file.data + 16) != image->width ||
      number_(file.data + 20) != image->height ||
      memcmp(file.data + 24, RGBA, sizeof RGBA) != 0)
  {
    return invalid_(image);
  }
  return walk_(image, file);
}
