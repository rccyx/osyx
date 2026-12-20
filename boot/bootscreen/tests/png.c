#include "assets/assets.h"
#include "check.h"

#include <string.h>
#include <zlib.h>

#define ICON "refind/icons/func_firmware.png"

struct png
{
  unsigned char bytes[65536];
  size_t size;
};

struct shape
{
  uint32_t width;
  uint32_t height;
  unsigned char filter;
};

static void put_(struct png* png, uint32_t value)
{
  png->bytes[png->size++] = (unsigned char)(value >> 24);
  png->bytes[png->size++] = (unsigned char)(value >> 16);
  png->bytes[png->size++] = (unsigned char)(value >> 8);
  png->bytes[png->size++] = (unsigned char)value;
}

static void chunk_(struct png* png, const char* kind, struct span payload)
{
  put_(png, (uint32_t)payload.size);
  const size_t start = png->size;
  memcpy(png->bytes + png->size, kind, 4);
  if (payload.size > 0)
    memcpy(png->bytes + png->size + 4, payload.data, payload.size);
  png->size += 4 + payload.size;
  put_(png, (uint32_t)crc32(0, png->bytes + start, (uInt)(payload.size + 4)));
}

// a 72x72 RGBA image the way magick writes PNG32 after -strip
static void encode_(struct shape shape, struct png* png)
{
  static unsigned char rows[(72 * 4 + 1) * 72];
  static unsigned char packed[sizeof rows + 1024];
  const size_t stride = (size_t)shape.width * 4 + 1;
  memset(rows, 0x7f, sizeof rows);
  for (size_t row = 0; row < shape.height; ++row)
    rows[row * stride] = shape.filter;
  uLongf length = sizeof packed;
  check(compress2(packed, &length, rows, stride * shape.height, 9) == Z_OK);
  const unsigned char signature[8] = {137, 80, 78, 71, 13, 10, 26, 10};
  memcpy(png->bytes, signature, sizeof signature);
  png->size = sizeof signature;
  unsigned char header[13] = {0, 0, 0, 0, 0, 0, 0, 0, 8, 6, 0, 0, 0};
  struct png scratch = {.size = 0};
  put_(&scratch, shape.width);
  put_(&scratch, shape.height);
  memcpy(header, scratch.bytes, 8);
  chunk_(png, "IHDR", (struct span){header, sizeof header});
  chunk_(png, "IDAT", (struct span){packed, length});
  chunk_(png, "IEND", (struct span){NULL, 0});
}

static size_t index_(const struct bundle* bundle)
{
  for (size_t index = 0; index < ASSETS_COUNT; ++index)
    if (!strcmp(bundle->images[index].name, ICON))
      return index;
  check(!"the firmware icon has a slot");
  return 0;
}

static enum status_code verdict_(const struct png* png)
{
  struct bundle bundle = {0};
  check(assets_open(&bundle).code == STATUS_OK);
  const size_t index = index_(&bundle);
  memcpy(bundle.bytes, png->bytes, png->size);
  bundle.images[index].size = png->size;
  const enum status_code code = assets_check(&bundle, index).code;
  assets_close(&bundle);
  return code;
}

static void accepts_rgba_png_of_the_expected_size(void)
{
  struct png png;
  encode_((struct shape){72, 72, 0}, &png);
  check(verdict_(&png) == STATUS_OK);
}

static void rejects_png_of_another_size(void)
{
  struct png png;
  encode_((struct shape){72, 71, 0}, &png);
  check(verdict_(&png) == STATUS_PNG);
}

static void rejects_corrupted_checksum(void)
{
  struct png png;
  encode_((struct shape){72, 72, 0}, &png);
  png.bytes[40] ^= 0x01;
  check(verdict_(&png) == STATUS_PNG);
}

static void rejects_bytes_after_iend(void)
{
  struct png png;
  encode_((struct shape){72, 72, 0}, &png);
  png.bytes[png.size++] = 0;
  check(verdict_(&png) == STATUS_PNG);
}

static void rejects_unknown_row_filter(void)
{
  struct png png;
  encode_((struct shape){72, 72, 5}, &png);
  check(verdict_(&png) == STATUS_PNG);
}

static void rejects_truncated_file(void)
{
  struct png png;
  encode_((struct shape){72, 72, 0}, &png);
  png.size -= 12;
  check(verdict_(&png) == STATUS_PNG);
}

int main(void)
{
  accepts_rgba_png_of_the_expected_size();
  rejects_png_of_another_size();
  rejects_corrupted_checksum();
  rejects_bytes_after_iend();
  rejects_unknown_row_filter();
  rejects_truncated_file();
}
