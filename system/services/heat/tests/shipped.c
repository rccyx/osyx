#include "shipped.h"

#include "options.h"

int main(void)
{
  struct heat_options values;
  check_shipped(heat_section(&values));
}
