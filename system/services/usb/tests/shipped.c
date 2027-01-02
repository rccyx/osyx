#include "shipped.h"

#include "options.h"

int main(void)
{
  struct usb_options values;
  check_shipped(usb_section(&values));
}
