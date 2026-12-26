#include "terminal/error.hpp"

#include <string>
#include <system_error>

namespace clock_app::terminal {
namespace {
class TerminalCategory final : public std::error_category
{
public:
  [[nodiscard]] const char* name() const noexcept override
  {
    return "terminal";
  }

  [[nodiscard]] std::string message(int code) const override
  {
    switch (static_cast<TerminalCondition>(code)) {
      case TerminalCondition::multiplexer:
        return "clock requires a direct Kitty terminal, outside tmux";
      case TerminalCondition::interactive_required:
        return "clock requires an interactive Kitty terminal";
      case TerminalCondition::foreground_required:
        return "clock must run in the foreground";
      case TerminalCondition::already_open:
        return "terminal already open";
      case TerminalCondition::not_open:
        return "terminal is not open";
      case TerminalCondition::missing_dimensions:
        return "Kitty did not report terminal pixel dimensions";
      case TerminalCondition::invalid_image:
        return "invalid terminal image";
      case TerminalCondition::graphics_unavailable:
        return "Kitty graphics support not detected. Use a direct Kitty terminal";
      case TerminalCondition::interrupted:
        return "terminal initialization interrupted";
      case TerminalCondition::graphics_rejected:
        return "Kitty graphics query failed";
      case TerminalCondition::write_stalled:
        return "terminal write made no progress";
    }
    return "unknown terminal error";
  }
};
}

std::error_code terminal_error(TerminalCondition condition)
{
  static const TerminalCategory category;
  return {static_cast<int>(condition), category};
}
}
