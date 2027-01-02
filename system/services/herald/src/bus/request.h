#ifndef HERALD_BUS_REQUEST_H
#define HERALD_BUS_REQUEST_H

#include "card/card.h"

#include <systemd/sd-bus.h>

// reads the arguments of Notify. a hint of the wrong type is skipped, the rest
// of the card still counts
__attribute__((warn_unused_result)) int read_request(sd_bus_message* msg,
                                                     struct request* request);
#endif
