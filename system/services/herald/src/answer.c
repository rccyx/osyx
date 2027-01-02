#include "answer.h"

#include "herald.h"
#include "report.h"

#include <stddef.h>
#include <stdio.h>
#include <string.h>
#include <systemd/sd-json.h>
#include <unistd.h>

struct ask
{
  const char* type;
  const char* token;
  uint32_t id;
  bool inside;
};

static const sd_json_dispatch_field FIELDS[] = {
    {"type", SD_JSON_VARIANT_STRING, sd_json_dispatch_const_string,
     offsetof(struct ask, type), SD_JSON_MANDATORY},
    {"token", SD_JSON_VARIANT_STRING, sd_json_dispatch_const_string,
     offsetof(struct ask, token), 0},
    {"id", SD_JSON_VARIANT_UNSIGNED, sd_json_dispatch_uint32,
     offsetof(struct ask, id), 0},
    {"inside", SD_JSON_VARIANT_BOOLEAN, sd_json_dispatch_stdbool,
     offsetof(struct ask, inside), 0},
    {0}};

static bool obey_(struct herald* herald, const struct ask* ask)
{
  if (!strcmp(ask->type, "click"))
    herald_click(herald, (struct click){ask->id, ask->token});
  else if (!strcmp(ask->type, "hover"))
    herald_hover(herald, (struct hover){ask->id, ask->inside});
  else if (!strcmp(ask->type, "remove"))
    herald_remove(herald, ask->id);
  else if (!strcmp(ask->type, "clear"))
    herald_clear(herald);
  else if (!strcmp(ask->type, "history"))
    herald_send_history(herald);
  else
    return false;
  return true;
}

void answer(struct herald* herald, const char* line)
{
  sd_json_variant* json = NULL;
  struct ask ask = {0};
  int rc = sd_json_parse(line, 0, &json, NULL, NULL);
  if (rc >= 0)
    rc = sd_json_dispatch(json, FIELDS, 0, &ask);
  report("understand the window", rc);
  if (rc >= 0 && !obey_(herald, &ask))
    dprintf(STDERR_FILENO, "herald: the window asked for \"%s\"\n", ask.type);
  sd_json_variant_unref(json);
}
