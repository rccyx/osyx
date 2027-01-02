#ifndef SYNC_NOTIFY_H
#define SYNC_NOTIFY_H
#include "options.h"
#include "sync/sync.h"

struct reporting
{
  enum failure previous;
  bool reported;
  struct sync_options options;
};
bool notify(enum failure reason);
struct rejection_text
{
  char body[71];
};
struct rejection_text rejection_message(const struct rejections* rejected);
void notify_rejected(const struct store* store, struct reporting* state);
void notify_success(const struct sync_options* options);
void notify_state(struct reporting* state, enum failure current);
#endif
