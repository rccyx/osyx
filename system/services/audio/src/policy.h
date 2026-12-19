#ifndef AUDIO_POLICY_H
#define AUDIO_POLICY_H
#include "changes.h"

struct route
{
  char current[256], pending[256], announced[256];
  instant due;
  struct activity changes;
};

struct selection
{
  const char* label;
  instant now;
};

void select_route(struct route* route, struct selection selection);
bool changed_route(struct route* route, instant now);
#endif
