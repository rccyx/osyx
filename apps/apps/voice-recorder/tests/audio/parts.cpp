#include "audio/parts.hpp"

#include "harness/check.hpp"

namespace {

using voice::audio::Parts;

void skips_the_gap_while_playing()
{
  const Parts parts{
      {.start = 0, .end = 2},
      {.start = 7, .end = 9}
  };
  check(voice::audio::second_after(parts, 3) == 8);
}

void stays_at_the_end_when_nothing_is_left()
{
  const Parts parts{
      {.start = 0, .end = 2}
  };
  const auto left = voice::audio::remaining(parts, 2);
  check(voice::audio::second_after(left, 0.4) == 2);
}

void moves_out_of_the_gap_to_the_closest_part()
{
  const Parts parts{
      {.start = 0, .end = 2},
      {.start = 7, .end = 9}
  };
  check(voice::audio::nearest(parts, 3) == 2);
  check(voice::audio::nearest(parts, 6) == 7);
}

}

int main()
{
  skips_the_gap_while_playing();
  stays_at_the_end_when_nothing_is_left();
  moves_out_of_the_gap_to_the_closest_part();
}
