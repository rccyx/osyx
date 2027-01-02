#include "shipped.h"

#include "options.h"

int main(void)
{
  struct herald_options values;
  check_shipped(herald_section(&values));
}
