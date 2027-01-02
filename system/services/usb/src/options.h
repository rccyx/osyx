#ifndef USB_OPTIONS_H
#define USB_OPTIONS_H
#include "settings.h"

enum
{
  MAX_IGNORED = 64,
  // vendor and product, like 1d6b:0002
  ID_LETTERS = 9
};

struct usb_options
{
  bool plugged_in, unplugged;
  // devices that never get a card
  char ignore[MAX_IGNORED][ID_LETTERS + 1];
  size_t ignored;
};

struct section usb_section(struct usb_options* values);
#endif
