#ifndef HERALD_CARD_PICTURE_H
#define HERALD_CARD_PICTURE_H

#include <stdbool.h>
#include <stddef.h>
#include <stdint.h>

// pixels as the sender describes them. they stay in the D-Bus message
struct pixels
{
  int32_t width, height, stride, bits, channels;
  bool alpha;
  const void* bytes;
  size_t size;
};

struct picture
{
  // NULL when the card has none
  char* path;
  int32_t width, height, stride;
  bool alpha;
};

// where the pixels of one card go
struct picture_source
{
  const struct pixels* pixels;
  const char* directory;
  uint32_t id;
};

// true only when every number fits the bytes that really came
bool pixels_valid(const struct pixels* pixels);

__attribute__((warn_unused_result)) int
picture_save(struct picture* picture, struct picture_source source);
// deletes the file too
void picture_drop(struct picture* picture);
#endif
