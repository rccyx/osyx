#ifndef HERALD_DND_H
#define HERALD_DND_H

#include "card/card.h"

#include <stdbool.h>
#include <stddef.h>

// both names are taken, no type can be called that
#define DND_OFF "off"
// nothing but what's urgent
#define DND_ON "on"

enum
{
  MAX_TYPES = 16,
  MAX_ALLOWED = 64,
  // bytes, with the zero at the end
  NAME_BYTES = 64
};

// one kind of Do Not Disturb, and the apps that still pop up during it
struct dnd_type
{
  char name[NAME_BYTES];
  char allow[MAX_ALLOWED][NAME_BYTES];
  size_t allowed;
};

struct dnd_types
{
  struct dnd_type items[MAX_TYPES];
  size_t count;
};

struct dnd
{
  const struct dnd_types* types;
  // "off", "on" or the name of a type
  const char* active;
};

// NULL when there's none with that name
const struct dnd_type* dnd_find(const struct dnd_types* types,
                                const char* name);
// "off", "on" or one of the types
bool dnd_exists(const struct dnd_types* types, const char* name);
// a type that was deleted while it's on lets nobody through but what's urgent
bool dnd_allows(struct dnd dnd, const struct card* card);
#endif
