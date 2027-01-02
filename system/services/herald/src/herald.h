#ifndef HERALD_H
#define HERALD_H

#include "deck.h"
#include "history.h"
#include "options.h"
#include "window.h"

#include <stdbool.h>
#include <stdint.h>
#include <systemd/sd-bus.h>
#include <systemd/sd-event.h>

struct places
{
  // the history, and the pictures of the cards that are still around
  char *state, *pictures;
  // the program that draws
  char* window;
};

struct herald
{
  struct places places;
  sd_event* event;
  sd_bus* bus;
  sd_event_source *timer, *settings_saved;
  struct settings settings;
  struct herald_options options;
  struct deck deck;
  struct history history;
  struct window window;
  // the Do Not Disturb that's on, or "off"
  char dnd[NAME_BYTES];
  uint32_t last;
};

struct click
{
  uint32_t id;
  // lets the program bring its own window to the front, or NULL
  const char* token;
};

struct hover
{
  uint32_t id;
  bool inside;
};

// a negative errno when it can't run, -EEXIST when another daemon draws the
// notifications
__attribute__((warn_unused_result)) int herald_open(struct herald* herald,
                                                    struct places places);
void herald_close(struct herald* herald);

// a new card, or a new version of one that's still around. NULL without memory
struct card* herald_receive(struct herald* herald,
                            const struct request* request);
// the program took its card back
void herald_recall(struct herald* herald, struct card* card);

// tells its program, then takes it out of the history too
void herald_click(struct herald* herald, struct click click);
void herald_hover(struct herald* herald, struct hover hover);
// the same, but its program never hears about a click
void herald_remove(struct herald* herald, uint32_t id);
void herald_clear(struct herald* herald);
void herald_send_history(struct herald* herald);
// "off", "on" or a type that exists
void herald_disturb(struct herald* herald, const char* dnd);
#endif
