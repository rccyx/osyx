#include "dnd.h"

#include <string.h>

const struct dnd_type* dnd_find(const struct dnd_types* types, const char* name)
{
  for (size_t i = 0; i < types->count; i++)
    if (!strcmp(types->items[i].name, name))
      return &types->items[i];
  return NULL;
}

bool dnd_exists(const struct dnd_types* types, const char* name)
{
  return !strcmp(name, DND_OFF) || !strcmp(name, DND_ON) ||
         dnd_find(types, name);
}

bool dnd_allows(struct dnd dnd, const struct card* card)
{
  if (card->urgent || !strcmp(dnd.active, DND_OFF))
    return true;
  const struct dnd_type* type = dnd_find(dnd.types, dnd.active);
  for (size_t i = 0; type && i < type->allowed; i++)
    if (!strcasecmp(type->allow[i], card->app))
      return true;
  return false;
}
