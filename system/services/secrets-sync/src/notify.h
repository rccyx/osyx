#ifndef SYNC_NOTIFY_H
#define SYNC_NOTIFY_H
#include "settings.h"
#include "sync/sync.h"

struct reporting
{
  enum failure previous;
  bool reported;
  struct settings settings;
};
bool notify(enum failure reason);
struct rejection_text
{
  char body[71];
};
struct rejection_text rejection_message(const struct rejections* rejected);
void notify_rejected(const struct store* store, struct reporting* state);
void notify_success(const struct settings* settings);
void notify_state(struct reporting* state, enum failure current);
#endif
