#include "shipped.h"

#include "options.h"

int main(void)
{
  struct pressure_options values;
  check_shipped(pressure_section(&values));
}
