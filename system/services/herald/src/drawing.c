#include "drawing.h"

#include "report.h"

#include <inttypes.h>
#include <stdio.h>
#include <stdlib.h>

void draw_card(struct window* window, struct drawing drawing)
{
  const struct card* card = drawing.card;
  const struct picture* picture = &card->picture;
  sd_json_variant* message = NULL;
  char* line = NULL;
  int rc = sd_json_buildo(
      &message, SD_JSON_BUILD_PAIR_STRING("type", "card"),
      SD_JSON_BUILD_PAIR_BOOLEAN("popup", card->popup),
      SD_JSON_BUILD_PAIR_BOOLEAN("kept", !card->transient),
      SD_JSON_BUILD_PAIR_BOOLEAN("stays", !card->deadline),
      SD_JSON_BUILD_PAIR_VARIANT("card", drawing.json),
      SD_JSON_BUILD_PAIR_CONDITION(
          picture->path != NULL, "picture",
          SD_JSON_BUILD_OBJECT(
              SD_JSON_BUILD_PAIR_STRING("path", picture->path),
              SD_JSON_BUILD_PAIR_INTEGER("width", picture->width),
              SD_JSON_BUILD_PAIR_INTEGER("height", picture->height),
              SD_JSON_BUILD_PAIR_INTEGER("stride", picture->stride),
              SD_JSON_BUILD_PAIR_BOOLEAN("alpha", picture->alpha))));
  if (rc >= 0)
    rc = sd_json_variant_format(message, SD_JSON_FORMAT_NEWLINE, &line);
  if (rc >= 0)
    window_send(window, line);
  report("draw a card", rc);
  free(line);
  sd_json_variant_unref(message);
}

void hide_card(struct window* window, const struct card* card)
{
  char line[48];
  snprintf(line, sizeof(line), "{\"type\":\"hide\",\"id\":%" PRIu32 "}\n",
           card->id);
  window_send(window, line);
}
