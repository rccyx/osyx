#include "terminal/input.hpp"

#include "harness/check.hpp"

#include <string_view>
#include <vector>

namespace {
using plate::Event;
using plate::Input;

std::vector<Event> _events(Input& input, std::string_view bytes)
{
  std::vector<Event> events;
  input.feed(bytes, events);
  return events;
}

void an_answer_split_in_two_reads_counts_once()
{
  Input input;
  check(_events(input, "\x1b_Gi=7,p=1;O").empty());
  check(_events(input, "K\x1b\\") == std::vector{Event::shown});
}

void a_failed_picture_is_refused()
{
  Input input;
  check(_events(input, "\x1b_Gi=7;EINVAL:bad\x1b\\") ==
        std::vector{Event::refused});
}

void arrows_do_nothing()
{
  Input input;
  check(_events(input, "\x1b[C\x1bOB").empty());
  check(_events(input, "\x1b[").empty());
  check(_events(input, "D").empty());
}

void quit_keys_quit_and_others_do_nothing()
{
  Input input;
  check(_events(input, "xq") == std::vector{Event::quit});
  check(_events(input, "\x03") == std::vector{Event::quit});
  check(_events(input, "\x1b") == std::vector{Event::quit});
}

void a_device_report_means_everything_is_answered()
{
  Input input;
  check(_events(input, "\x1b[?62;52;c") == std::vector{Event::settled});
}
}

int main()
{
  an_answer_split_in_two_reads_counts_once();
  a_failed_picture_is_refused();
  arrows_do_nothing();
  quit_keys_quit_and_others_do_nothing();
  a_device_report_means_everything_is_answered();
}
