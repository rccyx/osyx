#include "policy.h"

#include <string.h>

void select_route(struct route* r, struct selection s)
{
  if (!s.label || !*s.label) {
    r->due = 0;
    *r->pending = 0;
    return;
  }
  const char* label = s.label;
  if (strlen(label) >= sizeof(r->pending) || !strcmp(r->pending, label))
    return;
  stpcpy(r->pending, label);
  if (!*r->current) {
    stpcpy(r->current, label);
    stpcpy(r->announced, label);
  }
  r->due = strcmp(r->current, label) ? s.now + 1500 : 0;
}

bool changed_route(struct route* r, instant now)
{
  if (r->due && now >= r->due) {
    r->due = 0;
    stpcpy(r->current, r->pending);
    record_change(&r->changes, now);
  }
  if (r->changes.quiet_until > now)
    return false;
  r->changes.quiet_until = 0;
  if (r->due || !*r->pending || !strcmp(r->announced, r->current))
    return false;
  stpcpy(r->announced, r->current);
  return true;
}
