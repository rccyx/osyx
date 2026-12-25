#ifndef CLOCK_TERMINAL_IO_HPP
#define CLOCK_TERMINAL_IO_HPP

#include <chrono>
#include <poll.h>
#include <ryx/result.hpp>
#include <string_view>
#include <system_error>

namespace clock_app::terminal {
using Steady = std::chrono::steady_clock;
using Ms = std::chrono::milliseconds;

[[nodiscard]] int timeout_ms(Steady::time_point deadline);
[[nodiscard]] bool has_events(const pollfd& descriptor, short mask);
[[nodiscard]] ryx::Result<void, std::error_code> write_all(int tty,
                                                           std::string_view data);
}

#endif
