#ifndef CLOCK_TERMINAL_ERROR_HPP
#define CLOCK_TERMINAL_ERROR_HPP

#include <cstdint>
#include <system_error>

namespace clock_app::terminal {
enum class TerminalCondition : std::uint8_t
{
  multiplexer = 1,
  interactive_required,
  foreground_required,
  already_open,
  not_open,
  missing_dimensions,
  invalid_image,
  graphics_unavailable,
  graphics_rejected,
  interrupted,
  write_stalled
};

[[nodiscard]] std::error_code terminal_error(TerminalCondition condition);
}

#endif
