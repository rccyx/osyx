#ifndef HERALD_DRAWING_H
#define HERALD_DRAWING_H

#include "card/card.h"
#include "window.h"

struct drawing
{
  const struct card* card;
  // the card as the history keeps it too
  sd_json_variant* json;
};

// the messages about one card. a failure is reported here, the card itself is
// fine without a picture of it
void draw_card(struct window* window, struct drawing drawing);
void hide_card(struct window* window, const struct card* card);
#endif
