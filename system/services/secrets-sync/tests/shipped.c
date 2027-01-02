#include "shipped.h"

#include "options.h"

int main(void)
{
  struct sync_options values;
  check_shipped(sync_section(&values));
}
