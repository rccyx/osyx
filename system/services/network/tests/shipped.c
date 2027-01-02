#include "shipped.h"

#include "options.h"

int main(void)
{
  struct network_options values;
  check_shipped(network_section(&values));
}
