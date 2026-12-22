#include "terminal/input.hpp"

#include "terminal/terminal.hpp"

#include <algorithm>
#include <array>
#include <charconv>
#include <cstddef>
#include <optional>
#include <string_view>
#include <system_error>
#include <vector>

namespace clock_app::terminal {
namespace {

using Kind = EventKind;

[[nodiscard]] bool _number(std::string_view text, int& value)
{
  if (text.empty()) {
    return false;
  }
  const auto result =
      std::from_chars(text.data(), text.data() + text.size(), value);
  return result.ec == std::errc{} && result.ptr == text.data() + text.size() &&
         value >= 0;
}

void _key(unsigned char code, std::vector<Event>& events)
{
  switch (code) {
    case 3:
    case 4:
    case 26:
    case 27:
    case 28:
    case 'q':
    case 'Q':
      events.push_back({Kind::quit});
      break;
    case '\t':
      events.push_back({Kind::tab});
      break;
    case '\r':
    case '\n':
      events.push_back({Kind::enter});
      break;
    case ' ':
      events.push_back({Kind::space});
      break;
    case 's':
    case 'S':
      events.push_back({Kind::start});
      break;
    case 'p':
    case 'P':
      events.push_back({Kind::pause});
      break;
    case 'r':
    case 'R':
      events.push_back({Kind::reset});
      break;
    case 'd':
    case 'D':
      events.push_back({Kind::delete_lap});
      break;
    case 'l':
    case 'L':
      events.push_back({Kind::lap});
      break;
    default:
      if (code >= '0' && code <= '9') {
        events.push_back({Kind::digit, code - '0'});
      }
      break;
  }
}

bool _mouse_fields(std::string_view params, std::array<int, 3>& fields)
{
  for (auto& field : fields) {
    const auto separator = params.find(';');
    if ((separator == std::string_view::npos) != (&field == &fields.back()) ||
        !_number(params.substr(0, separator), field))
    {
      return false;
    }
    params = params.substr(separator == std::string_view::npos ? params.size()
                                                               : separator + 1U);
  }
  return true;
}

void _mouse(std::string_view params, std::vector<Event>& events)
{
  std::array<int, 3> fields{};
  if (!params.starts_with('<') || !_mouse_fields(params.substr(1), fields)) {
    return;
  }
  const auto [button, x, y] = fields;
  const auto bits = static_cast<unsigned int>(button);
  if (x < 1 || y < 1 || (bits & (32U | 128U)) != 0U) {
    return;
  }
  const auto action = bits & (64U | 3U);
  switch (action) {
    case 0:
      events.push_back({Kind::click, 0, x - 1, y - 1});
      break;
    case 64:
    case 65:
      events.push_back({Kind::scroll, action == 64U ? -1 : 1, x - 1, y - 1});
      break;
    default:
      break;
  }
}

std::optional<unsigned int> _key_flags(std::string_view fields)
{
  const auto field = fields.substr(0, fields.find(';'));
  const auto colon = field.find(':');
  int modifiers{};
  if (!_number(field.substr(0, colon), modifiers) || modifiers < 1) {
    return std::nullopt;
  }
  if (colon != std::string_view::npos) {
    int event_type{};
    if (!_number(field.substr(colon + 1U), event_type) || event_type == 3) {
      return std::nullopt;
    }
  }
  return static_cast<unsigned int>(modifiers - 1);
}

void _unicode_key(std::string_view params, std::vector<Event>& events)
{
  const auto separator = params.find(';');
  const auto code_field = params.substr(0, separator);
  int code{};
  if (!_number(code_field.substr(0, code_field.find(':')), code)) {
    return;
  }
  const auto flags = separator == std::string_view::npos
                         ? std::optional{0U}
                         : _key_flags(params.substr(separator + 1U));
  if (!flags) {
    return;
  }
  if ((*flags & 4U) != 0U &&
      std::string_view("cdz\\").contains(static_cast<char>(code)) && code <= 127)
  {
    events.push_back({Kind::quit});
    return;
  }
  if ((*flags & (2U | 4U | 8U)) != 0U || code > 127) {
    return;
  }
  if (code == 9 && (*flags & 1U) != 0U) {
    events.push_back({Kind::backtab});
    return;
  }
  _key(static_cast<unsigned char>(code), events);
}

void _csi(std::string_view sequence, std::vector<Event>& events)
{
  const char final = sequence.back();
  const auto params = sequence.substr(0, sequence.size() - 1U);
  if (final == 'M') {
    _mouse(params, events);
    return;
  }
  if (final == 'u') {
    _unicode_key(params, events);
    return;
  }
  if (!params.empty() && (params.front() < '0' || params.front() > '9')) {
    return;
  }
  switch (final) {
    case 'A':
      events.push_back({Kind::up});
      break;
    case 'B':
      events.push_back({Kind::down});
      break;
    case 'C':
      events.push_back({Kind::right});
      break;
    case 'D':
      events.push_back({Kind::left});
      break;
    case 'Z':
      events.push_back({Kind::backtab});
      break;
    default:
      break;
  }
}

[[nodiscard]] bool _final_byte(char c)
{
  return c >= '@' && c <= '~';
}

std::size_t _control_string(std::string_view bytes)
{
  const auto end = bytes.find("\x1b\\", 2U);
  const auto bell =
      bytes[1] == ']' ? bytes.find('\a', 2U) : std::string_view::npos;
  if (bell < end) {
    return bell + 1U;
  }
  return end == std::string_view::npos ? 0U : end + 2U;
}

std::size_t _consume(std::string_view bytes, std::vector<Event>& events)
{
  if (bytes.front() != '\x1b') {
    _key(static_cast<unsigned char>(bytes.front()), events);
    return 1;
  }
  if (bytes.size() < 2U) {
    return 0;
  }
  const char kind = bytes[1];
  if (kind == '[' || kind == 'O') {
    const auto sequence = bytes.substr(2U);
    const auto* const end = std::ranges::find_if(sequence, _final_byte);
    if (end == sequence.end()) {
      return 0;
    }
    const auto length = static_cast<std::size_t>(end - sequence.begin()) + 1U;
    _csi(sequence.substr(0, length), events);
    return 2U + length;
  }
  if (std::string_view("_]P^X").contains(kind)) {
    return _control_string(bytes);
  }
  return 2U;
}

}

void Input::feed(std::string_view data, std::vector<Event>& events)
{
  _pending.append(data);
  std::size_t consumed = 0;
  while (consumed < _pending.size()) {
    const auto count =
        _consume(std::string_view(_pending).substr(consumed), events);
    if (count == 0) {
      break;
    }
    consumed += count;
  }
  _pending.erase(0, consumed);
  if (_pending.size() > 16'384U) {
    _pending.clear();
  }
}

void Input::expire(std::vector<Event>& events)
{
  if (_pending == "\x1b") {
    events.push_back({Kind::quit});
  }
  _pending.clear();
}

bool Input::pending() const noexcept
{
  return !_pending.empty();
}

}
