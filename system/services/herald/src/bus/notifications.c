#include "bus/bus.h"
#include "bus/request.h"
#include "herald.h"

#include <errno.h>
#include <string.h>

static int capabilities_(sd_bus_message* msg, void* data, sd_bus_error* error)
{
  (void)data;
  (void)error;
  return sd_bus_reply_method_return(
      msg, "as", 6, "actions", "body", "icon-static", "persistence",
      "x-canonical-private-synchronous", "x-dunst-stack-tag");
}

static int information_(sd_bus_message* msg, void* data, sd_bus_error* error)
{
  (void)data;
  (void)error;
  return sd_bus_reply_method_return(msg, "ssss", "herald", "OSyx", "1", "1.2");
}

static int notify_(sd_bus_message* msg, void* data, sd_bus_error* error)
{
  (void)error;
  struct request request;
  const int rc = read_request(msg, &request);
  if (rc < 0)
    return rc;
  const struct card* card = herald_receive(data, &request);
  return card ? sd_bus_reply_method_return(msg, "u", card->id) : -ENOMEM;
}

static int recall_(sd_bus_message* msg, void* data, sd_bus_error* error)
{
  struct herald* herald = data;
  uint32_t id;
  const int rc = sd_bus_message_read(msg, "u", &id);
  if (rc < 0)
    return rc;
  struct card* card = deck_find(&herald->deck, id);
  const char* sender = sd_bus_message_get_sender(msg);
  if (card && (!sender || strcmp(card->sender, sender) != 0))
    return sd_bus_error_setf(error, SD_BUS_ERROR_ACCESS_DENIED,
                             "notification %u belongs to another program", id);
  if (card)
    herald_recall(herald, card);
  return sd_bus_reply_method_return(msg, NULL);
}

const sd_bus_vtable NOTIFICATION_METHODS[] = {
    SD_BUS_VTABLE_START(0),
    SD_BUS_METHOD("GetCapabilities", NULL, "as", capabilities_,
                  SD_BUS_VTABLE_UNPRIVILEGED),
    SD_BUS_METHOD("GetServerInformation", NULL, "ssss", information_,
                  SD_BUS_VTABLE_UNPRIVILEGED),
    SD_BUS_METHOD("Notify", "susssasa{sv}i", "u", notify_,
                  SD_BUS_VTABLE_UNPRIVILEGED),
    SD_BUS_METHOD("CloseNotification", "u", NULL, recall_,
                  SD_BUS_VTABLE_UNPRIVILEGED),
    SD_BUS_SIGNAL("NotificationClosed", "uu", 0),
    SD_BUS_SIGNAL("ActionInvoked", "us", 0),
    SD_BUS_SIGNAL("ActivationToken", "us", 0),
    SD_BUS_VTABLE_END};
