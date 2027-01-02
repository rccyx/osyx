#ifndef HERALD_CARD_H
#define HERALD_CARD_H

#include "card/picture.h"
#include "changes.h"

#include <stdbool.h>
#include <stdint.h>
#include <systemd/sd-json.h>

// what a program asked for. every pointer belongs to its D-Bus message
struct request
{
  const char *sender, *program, *icon, *title, *body, *tag;
  uint32_t replaces;
  int32_t timeout;
  // percent, only there when measured
  unsigned progress;
  bool measured, urgent, transient, clickable;
  struct pixels pixels;
};

struct card
{
  uint32_t id;
  // the bus name that hears about clicks, and the program as it named itself
  char *sender, *program;
  char *app, *title, *body, *icon, *site, *tag;
  struct picture picture;
  int64_t time;
  int32_t timeout;
  unsigned progress;
  bool measured, urgent, transient, clickable;
  bool popup;
  // when it leaves the screen, zero when it stays
  instant deadline;
};

// NULL without memory
struct card* card_make(const struct request* request);
void card_free(struct card* card);

// how many milliseconds it's on screen, zero when it stays until it's clicked.
// usual is for a program that didn't say
instant card_lifetime(const struct card* card, instant usual);

// what the window gets and the history keeps
__attribute__((warn_unused_result)) int card_json(const struct card* card,
                                                  sd_json_variant** json);
#endif
