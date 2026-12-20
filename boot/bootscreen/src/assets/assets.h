#ifndef BOOTSCREEN_ASSETS_H
#define BOOTSCREEN_ASSETS_H

#include "../render/render.h"
#include "../status.h"

#include <stdbool.h>
#include <stddef.h>
#include <stdint.h>

#define ASSETS_IMAGE_MAX ((size_t)10 * 1024 * 1024)
#define ASSETS_BUNDLE_MAX ((size_t)32 * 1024 * 1024)
#define ASSETS_COUNT (8 + RENDER_FRAMES)

struct image
{
  char name[40];
  uint32_t width;
  uint32_t height;
  size_t offset;
  size_t size;
};

// every image lives in one buffer, so a bundle is a single allocation
struct bundle
{
  struct image images[ASSETS_COUNT];
  unsigned char* bytes;
  size_t used;
};

struct span
{
  const unsigned char* data;
  size_t size;
};

struct buffer
{
  unsigned char* data;
  size_t size;
};

struct source
{
  size_t index;
  const char* path;
};

__attribute__((warn_unused_result)) struct status
assets_open(struct bundle* bundle);
void assets_close(struct bundle* bundle);
struct span assets_bytes(const struct bundle* bundle, size_t index);
bool assets_equal(const struct bundle* left, const struct bundle* right);
__attribute__((warn_unused_result)) struct status
assets_read(struct bundle* bundle, struct source source);
__attribute__((warn_unused_result)) struct status
assets_load(struct bundle* bundle, const char* root);
__attribute__((warn_unused_result)) struct status
assets_store(const char* path, struct span bytes);
__attribute__((warn_unused_result)) struct status
assets_check(const struct bundle* bundle, size_t index);
__attribute__((warn_unused_result)) struct status
assets_send(const struct bundle* bundle);
__attribute__((warn_unused_result)) struct status
assets_receive(int socket, struct bundle* bundle);
void assets_reply(int socket, bool success);

#endif
