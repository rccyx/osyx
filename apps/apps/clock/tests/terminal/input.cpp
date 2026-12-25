#include "terminal/input.hpp"

#include "harness/check.hpp"
#include "terminal/terminal.hpp"

#include <algorithm>
#include <array>
#include <string_view>
#include <utility>
#include <vector>

namespace {
using clock_app::Event;
using clock_app::EventKind;
using clock_app::terminal::Input;

std::vector<Event> _decode(std::string_view bytes)
{
  Input input;
  std::vector<Event> events;
  input.feed(bytes, events);
  return events;
}

bool _decodes_to(std::string_view bytes, EventKind kind)
{
  const auto events = _decode(bytes);
  return events.size() == 1 && events.front().kind == kind;
}

void cursor_key_split_across_reads_is_one_event()
{
  Input input;
  std::vector<Event> events;
  input.feed("\x1b", events);
  input.feed("[", events);
  check(events.empty() && input.pending());
  input.feed("D", events);
  check(events.size() == 1 && events.front().kind == EventKind::left);
}

void wheel_split_across_reads_reports_zero_based_pixels()
{
  Input input;
  std::vector<Event> events;
  input.feed("\x1b[<65;100;2", events);
  input.feed("00M", events);
  check(events.size() == 1);
  const auto& wheel = events.front();
  check(wheel.kind == EventKind::scroll && wheel.value == 1);
  check(wheel.x == 99 && wheel.y == 199);
}

void wheel_up_scrolls_backwards()
{
  const auto events = _decode("\x1b[<64;10;20M");
  check(events.size() == 1 && events.front().value == -1);
}

void click_counts_the_press_and_not_the_release()
{
  const auto events = _decode("\x1b[<0;20;30M\x1b[<0;20;30m");
  check(events.size() == 1 && events.front().kind == EventKind::click);
  check(events.front().x == 19 && events.front().y == 29);
}

void mouse_outside_the_window_is_ignored()
{
  check(_decode("\x1b[<0;0;2M").empty());
}

void mouse_motion_is_ignored()
{
  check(_decode("\x1b[<32;15;20M").empty());
}

void terminal_replies_are_not_keys()
{
  check(_decode("\x1b_Gi=12;OK\x1b\\\x1b[?62;4c").empty());
}

void letters_work_in_both_cases()
{
  constexpr std::array keys{
      std::pair{"sS", EventKind::start     },
      std::pair{"pP", EventKind::pause     },
      std::pair{"rR", EventKind::reset     },
      std::pair{"lL", EventKind::lap       },
      std::pair{"dD", EventKind::delete_lap},
      std::pair{"qQ", EventKind::quit      }
  };
  for (const auto& [letters, kind] : keys) {
    const auto events = _decode(letters);
    check(events.size() == 2);
    check(std::ranges::all_of(
        events, [kind](const Event& event) { return event.kind == kind; }));
  }
}

void digit_carries_its_value()
{
  const auto events = _decode("7");
  check(events.size() == 1 && events.front().kind == EventKind::digit);
  check(events.front().value == 7);
}

void shift_tab_goes_backwards()
{
  check(_decodes_to("\t", EventKind::tab));
  check(_decodes_to("\x1b[Z", EventKind::backtab));
  check(_decodes_to("\x1b[9;2u", EventKind::backtab));
}

void kitty_keyboard_escape_and_control_c_quit()
{
  check(_decodes_to("\x1b[27u", EventKind::quit));
  check(_decodes_to("\x1b[99;5u", EventKind::quit));
}

void kitty_keyboard_key_release_is_ignored()
{
  check(_decode("\x1b[114;1:3u").empty());
}

void lone_escape_quits_only_after_the_timeout()
{
  Input input;
  std::vector<Event> events;
  input.feed("\x1b", events);
  check(events.empty());
  input.expire(events);
  check(events.size() == 1 && events.front().kind == EventKind::quit);
}

void unfinished_sequence_is_dropped_after_the_timeout()
{
  Input input;
  std::vector<Event> events;
  input.feed("\x1b[<0;10", events);
  input.expire(events);
  check(events.empty() && !input.pending());
}
}

int main()
{
  cursor_key_split_across_reads_is_one_event();
  wheel_split_across_reads_reports_zero_based_pixels();
  wheel_up_scrolls_backwards();
  click_counts_the_press_and_not_the_release();
  mouse_outside_the_window_is_ignored();
  mouse_motion_is_ignored();
  terminal_replies_are_not_keys();
  letters_work_in_both_cases();
  digit_carries_its_value();
  shift_tab_goes_backwards();
  kitty_keyboard_escape_and_control_c_quit();
  kitty_keyboard_key_release_is_ignored();
  lone_escape_quits_only_after_the_timeout();
  unfinished_sequence_is_dropped_after_the_timeout();
}
