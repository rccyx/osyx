#ifndef HERALD_BUS_H
#define HERALD_BUS_H

#include "card/card.h"

#include <systemd/sd-bus.h>

#define NOTIFICATIONS "org.freedesktop.Notifications"
#define NOTIFICATIONS_PATH "/org/freedesktop/Notifications"
#define HERALD "org.osyx.Herald"
#define HERALD_PATH "/org/osyx/Herald"

struct herald;

// the numbers come from the notification standard
enum reason
{
  EXPIRED = 1,
  DISMISSED = 2,
  RECALLED = 3
};

struct closing
{
  struct card* card;
  enum reason reason;
};

struct press
{
  const struct card* card;
  // lets the program bring its own window to the front, or NULL
  const char* token;
};

// connects and takes the name. -EEXIST when another daemon has it
__attribute__((warn_unused_result)) int bus_open(struct herald* herald);

// what programs call, and what our own switches call
extern const sd_bus_vtable NOTIFICATION_METHODS[];
extern const sd_bus_vtable CONTROL_METHODS[];

// only the program that sent the card hears these, and nobody when herald sent
// it. a negative errno from sd-bus when it fails
__attribute__((warn_unused_result)) int bus_closed(sd_bus* bus,
                                                   struct closing closing);
__attribute__((warn_unused_result)) int bus_clicked(sd_bus* bus,
                                                    struct press press);
#endif
