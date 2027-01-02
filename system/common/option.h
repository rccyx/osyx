#ifndef SERVICES_OPTION_H
#define SERVICES_OPTION_H
#include <stdbool.h>
#include <stddef.h>
#include <tomlc17.h>

struct range
{
  unsigned low, high;
};

// too much of something, for too long
struct limit
{
  unsigned above, seconds;
};

// one line of a section
struct option
{
  const char* name;
  // where the value goes
  size_t offset;
  enum
  {
    // a bool
    SWITCH,
    // an unsigned in seconds, from a text like "10s"
    DURATION,
    // a struct limit, like { above = "95%", for = "30s" }
    SHARE_LIMIT,
    // the same with a temperature, like "80C"
    HEAT_LIMIT,
    // whatever read fills in
    SPECIAL
  } kind;
  // seconds for a DURATION, percent or Celsius for a limit
  struct range range;
  // goes after the name in the card, like "has to be an address". only a
  // SWITCH has its own
  const char* expects;
  bool (*read)(toml_datum_t value, void* field);
};

// the start of an option whose name in the file is also its field
#define FIELD(type, field) .name = #field, .offset = offsetof(type, field)

struct slot
{
  const struct option* option;
  void* field;
};

// false when the value isn't what the option takes
__attribute__((warn_unused_result)) bool read_option(struct slot slot,
                                                     toml_datum_t value);
#endif
