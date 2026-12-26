#include "terminal/input.hpp"

#include <algorithm>
#include <cstddef>
#include <optional>
#include <string>
#include <string_view>
#include <vector>

namespace plate {
namespace {
constexpr std::string_view REPLY = "\x1b_G";
constexpr std::string_view REPLY_END = "\x1b\\";

std::size_t _reply_length(std::string_view text)
{
  const auto end = text.find(REPLY_END, REPLY.size());
  return end == std::string_view::npos ? 0 : end + REPLY_END.size();
}

std::size_t _sequence_length(std::string_view text)
{
  const auto* const end = std::ranges::find_if(
      text.substr(2), [](char letter) { return letter >= '@' && letter <= '~'; });
  return end == text.end() ? 0 : static_cast<std::size_t>(end - text.begin()) + 1;
}

std::size_t _length(std::string_view text)
{
  if (text.starts_with(REPLY)) {
    return _reply_length(text);
  }
  if (text.starts_with("\x1b[") || text.starts_with("\x1bO")) {
    return _sequence_length(text);
  }
  return 1;
}

std::optional<Event> _read(std::string_view token)
{
  if (token.starts_with(REPLY)) {
    const auto answer = token.substr(0, token.size() - REPLY_END.size());
    return answer.ends_with(";OK") ? Event::shown : Event::refused;
  }
  if (token.starts_with("\x1b[?") && token.ends_with('c')) {
    return Event::settled;
  }
  const auto quits =
      token == "q" || token == "Q" || token == "\x03" || token == "\x1b";
  return quits ? std::optional(Event::quit) : std::nullopt;
}
}

void Input::feed(std::string_view bytes, std::vector<Event>& events)
{
  _pending += bytes;
  std::string_view left = _pending;
  while (!left.empty()) {
    const auto length = _length(left);
    if (length == 0) {
      break;
    }
    if (const auto event = _read(left.substr(0, length))) {
      events.push_back(*event);
    }
    left.remove_prefix(length);
  }
  _pending.erase(0, _pending.size() - left.size());
}
}
