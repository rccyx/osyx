#include "shipped.h"

#include "options.h"

int main(void)
{
  struct audio_options values;
  check_shipped(audio_section(&values));
}
