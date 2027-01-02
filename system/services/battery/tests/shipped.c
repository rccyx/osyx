#include "shipped.h"

#include "options.h"

int main(void)
{
  struct battery_options values;
  check_shipped(battery_section(&values));
}
