#include "card/picture.h"

#include "check.h"

static const char BYTES[4 * 4 * 4] = {0};

static struct pixels square_(void)
{
  return (struct pixels){.width = 4,
                         .height = 4,
                         .stride = 16,
                         .bits = 8,
                         .channels = 4,
                         .alpha = true,
                         .bytes = BYTES,
                         .size = sizeof(BYTES)};
}

static void honest_pixels_pass_(void)
{
  const struct pixels pixels = square_();
  check(pixels_valid(&pixels));
}

static void the_last_row_can_miss_its_padding_(void)
{
  struct pixels pixels = square_();
  pixels.width = 3;
  pixels.size = 16 * 3 + 12;
  check(pixels_valid(&pixels));
  pixels.size--;
  check(!pixels_valid(&pixels));
}

static void sizes_larger_than_the_bytes_are_refused_(void)
{
  struct pixels pixels = square_();
  pixels.height = 5;
  check(!pixels_valid(&pixels));
  pixels = square_();
  pixels.stride = INT32_MAX;
  check(!pixels_valid(&pixels));
}

static void impossible_numbers_are_refused_(void)
{
  const int32_t sides[] = {0, -1, 513, INT32_MAX, INT32_MIN};
  for (size_t i = 0; i < sizeof(sides) / sizeof(*sides); i++) {
    struct pixels wide = square_();
    wide.width = sides[i];
    check(!pixels_valid(&wide));
    struct pixels tall = square_();
    tall.height = sides[i];
    check(!pixels_valid(&tall));
  }
  struct pixels pixels = square_();
  pixels.stride = 15;
  check(!pixels_valid(&pixels));
}

static void unknown_formats_are_refused_(void)
{
  struct pixels pixels = square_();
  pixels.alpha = false;
  check(!pixels_valid(&pixels));
  pixels = square_();
  pixels.bits = 16;
  check(!pixels_valid(&pixels));
  pixels = (struct pixels){0};
  check(!pixels_valid(&pixels));
}

int main(void)
{
  honest_pixels_pass_();
  the_last_row_can_miss_its_padding_();
  sizes_larger_than_the_bytes_are_refused_();
  impossible_numbers_are_refused_();
  unknown_formats_are_refused_();
}
