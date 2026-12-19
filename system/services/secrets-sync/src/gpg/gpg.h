#ifndef SYNC_GPG_H
#define SYNC_GPG_H
#include <stdbool.h>
#include <stddef.h>

enum validation
{
  FAILED,
  INVALID,
  ACCEPTED,
  WRONG_KEY,
  UNENCRYPTED,
  UNSUPPORTED
};

struct fingerprint
{
  char hex[65];
};

struct recipients
{
  struct fingerprint primary;
  struct fingerprint* encryption;
  size_t count;
};

__attribute__((warn_unused_result)) bool inspection_home(void);
__attribute__((warn_unused_result)) enum validation
load_recipients(int fd, struct recipients* keys);
__attribute__((warn_unused_result)) enum validation
match_marker(int fd, const struct recipients* keys);
__attribute__((warn_unused_result)) enum validation
validate(int fd, const struct recipients* keys);
void recipients_free(struct recipients* keys);
#endif
