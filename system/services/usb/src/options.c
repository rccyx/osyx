#include "options.h"

#include <stdint.h>
#include <string.h>

static const struct usb_options DEFAULTS = {.plugged_in = true,
                                            .unplugged = true};

static bool identifies_(const char* id)
{
  static const char HEX[] = "0123456789abcdefABCDEF";
  return strlen(id) == ID_LETTERS && strspn(id, HEX) == 4 && id[4] == ':' &&
         strspn(id + 5, HEX) == 4;
}

static bool read_ids_(toml_datum_t value, void* field)
{
  struct usb_options* options = field;
  if (value.type != TOML_ARRAY || value.u.arr.size > MAX_IGNORED)
    return false;
  for (int32_t i = 0; i < value.u.arr.size; i++) {
    const toml_datum_t id = value.u.arr.elem[i];
    if (id.type != TOML_STRING || !identifies_(id.u.s))
      return false;
    stpcpy(options->ignore[i], id.u.s);
  }
  options->ignored = (size_t)value.u.arr.size;
  return true;
}

static const struct option OPTIONS[] = {
    {FIELD(struct usb_options, plugged_in), .kind = SWITCH},
    {FIELD(struct usb_options, unplugged), .kind = SWITCH},
    // fills two fields, so it gets all of them
    {.name = "ignore",
     .offset = 0,
     .kind = SPECIAL,
     .expects = "has to be a list of IDs from lsusb, like [\"1d6b:0002\"]",
     .read = read_ids_}};

struct section usb_section(struct usb_options* values)
{
  return (struct section){.name = "usb",
                          .options = OPTIONS,
                          .count = sizeof(OPTIONS) / sizeof(*OPTIONS),
                          .defaults = &DEFAULTS,
                          .values = values,
                          .size = sizeof(*values)};
}
