#include "shipped.h"

#include "options.h"

int main(void)
{
  struct disk_options values;
  check_shipped(disk_section(&values));
}
