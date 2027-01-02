#include "bus/bus.h"

#include "herald.h"

int bus_open(struct herald* herald)
{
  int rc = sd_bus_open_user(&herald->bus);
  if (rc >= 0)
    rc = sd_bus_set_exit_on_disconnect(herald->bus, true);
  if (rc >= 0)
    rc = sd_bus_attach_event(herald->bus, herald->event,
                             SD_EVENT_PRIORITY_NORMAL);
  if (rc >= 0)
    rc = sd_bus_add_object_vtable(herald->bus, NULL, NOTIFICATIONS_PATH,
                                  NOTIFICATIONS, NOTIFICATION_METHODS, herald);
  if (rc >= 0)
    rc = sd_bus_add_object_vtable(herald->bus, NULL, HERALD_PATH, HERALD,
                                  CONTROL_METHODS, herald);
  if (rc >= 0)
    rc = sd_bus_request_name(herald->bus, NOTIFICATIONS, 0);
  return rc;
}

int bus_closed(sd_bus* bus, struct closing closing)
{
  if (!*closing.card->sender)
    return 0;
  return sd_bus_emit_signal_to(bus, closing.card->sender, NOTIFICATIONS_PATH,
                               NOTIFICATIONS, "NotificationClosed", "uu",
                               closing.card->id, (uint32_t)closing.reason);
}

int bus_clicked(sd_bus* bus, struct press press)
{
  const struct card* card = press.card;
  int rc = 0;
  if (press.token)
    rc = sd_bus_emit_signal_to(bus, card->sender, NOTIFICATIONS_PATH,
                               NOTIFICATIONS, "ActivationToken", "us", card->id,
                               press.token);
  if (rc >= 0)
    rc = sd_bus_emit_signal_to(bus, card->sender, NOTIFICATIONS_PATH,
                               NOTIFICATIONS, "ActionInvoked", "us", card->id,
                               "default");
  return rc;
}
