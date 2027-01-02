#ifndef NETWORK_ROUTES_H
#define NETWORK_ROUTES_H
#include "options.h"

#include <linux/if.h>
#include <stddef.h>

enum
{
  MAX_TUNNELS = 16,
  MAX_LINKS = 256
};
enum destination
{
  PRIMARY,
  SECONDARY,
  IPV4,
  IPV6,
  PRIVATE,
  TARGETS
};

struct tunnel
{
  char name[IFNAMSIZ];
  unsigned index;
};
struct paths
{
  bool uplink;
  struct tunnel tunnels[MAX_TUNNELS];
  size_t count;
  unsigned via[TARGETS];
  unsigned gateway;
};

struct routes
{
  int fd;
  bool dirty;
  unsigned sequence;
  enum
  {
    IDLE,
    LINKS,
    DEFAULTS,
    LOOKUP
  } phase;
  enum destination target;
  unsigned physical[MAX_LINKS];
  size_t count;
  struct paths pending;
};

const char* destination(const struct network_options* options,
                        enum destination target);
__attribute__((warn_unused_result)) int routes_open(struct routes* routes);
// returns one for a complete snapshot, zero while pending, negative errno on
// failure
__attribute__((warn_unused_result)) int
routes_read(struct routes* routes, const struct network_options* options);
#endif
