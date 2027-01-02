#include "options.h"

#include <arpa/inet.h>
#include <string.h>

const struct network_options NETWORK_DEFAULTS = {.internet = true,
                                                 .vpn = true,
                                                 .probes = true,
                                                 .check_every = 10,
                                                 .primary = "1.1.1.1",
                                                 .secondary = "8.8.8.8"};

static bool is_address_(toml_datum_t value)
{
  struct in6_addr ip;
  return value.type == TOML_STRING && value.u.str.len < INET6_ADDRSTRLEN &&
         (inet_pton(AF_INET, value.u.s, &ip) == 1 ||
          inet_pton(AF_INET6, value.u.s, &ip) == 1);
}

static bool read_vpn_address_(toml_datum_t value, void* field)
{
  char* address = field;
  if (value.type == TOML_STRING && !value.u.str.len) {
    *address = 0;
    return true;
  }
  if (!is_address_(value))
    return false;
  stpcpy(address, value.u.s);
  return true;
}

// an empty list keeps the default addresses. nothing connects to them then, the
// kernel only says which way they'd go
static bool read_check_addresses_(toml_datum_t value, void* field)
{
  struct network_options* options = field;
  if (value.type != TOML_ARRAY || value.u.arr.size > 2)
    return false;
  const int32_t count = value.u.arr.size;
  for (int32_t i = 0; i < count; i++)
    if (!is_address_(value.u.arr.elem[i]))
      return false;
  options->probes = count > 0;
  if (!options->probes)
    return true;
  stpcpy(options->primary, value.u.arr.elem[0].u.s);
  // one address gets a second try instead
  stpcpy(options->secondary, value.u.arr.elem[count - 1].u.s);
  return true;
}

static const struct option OPTIONS[] = {
    {FIELD(struct network_options, internet), .kind = SWITCH},
    {FIELD(struct network_options, vpn), .kind = SWITCH},
    // fills more than one field, so it gets all of them
    {.name = "check_addresses",
     .offset = 0,
     .kind = SPECIAL,
     .expects = "has to be a list of up to two IP addresses, like "
                "[\"1.1.1.1\", \"8.8.8.8\"]",
     .read = read_check_addresses_},
    {FIELD(struct network_options, check_every), .kind = DURATION,
     .range = {1, 3600}, .expects = "has to be a time from \"1s\" to \"1h\""},
    {FIELD(struct network_options, vpn_address), .kind = SPECIAL,
     .expects = "has to be an IP address like \"10.0.0.1\", or empty",
     .read = read_vpn_address_}};

struct section network_section(struct network_options* values)
{
  return (struct section){.name = "network",
                          .options = OPTIONS,
                          .count = sizeof(OPTIONS) / sizeof(*OPTIONS),
                          .defaults = &NETWORK_DEFAULTS,
                          .values = values,
                          .size = sizeof(*values)};
}
