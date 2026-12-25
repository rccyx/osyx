#include "terminal/io.hpp"

#include "terminal/error.hpp"

#include <algorithm>
#include <cerrno>
#include <chrono>
#include <climits>
#include <cstddef>
#include <poll.h>
#include <ryx/result.hpp>
#include <string_view>
#include <sys/types.h>
#include <system_error>
#include <unistd.h>

namespace clock_app::terminal {
namespace {
constexpr auto IO_TIMEOUT = Ms{1000};

ryx::Result<void, std::error_code> _wait_writable(int tty,
                                                  Steady::time_point deadline)
{
  pollfd descriptor{.fd = tty, .events = POLLOUT, .revents = 0};
  int ready{};
  do {
    ready = ::poll(&descriptor, 1U, timeout_ms(deadline));
  } while (ready < 0 && errno == EINTR && Steady::now() < deadline);
  if (ready == 0 || Steady::now() >= deadline) {
    return ryx::err(std::make_error_code(std::errc::timed_out));
  }
  if (ready < 0 || !has_events(descriptor, POLLOUT)) {
    return ryx::err(std::error_code(errno, std::generic_category()));
  }
  return ryx::ok();
}

ryx::Result<void, std::error_code> _retry_write(int tty,
                                                Steady::time_point deadline)
{
  if (errno == EINTR && Steady::now() < deadline) {
    return ryx::ok();
  }
  if (errno == EAGAIN || errno == EWOULDBLOCK) {
    return _wait_writable(tty, deadline);
  }
  return ryx::err(std::error_code(errno, std::generic_category()));
}

}

int timeout_ms(Steady::time_point deadline)
{
  const auto remaining = std::chrono::ceil<Ms>(deadline - Steady::now()).count();
  return static_cast<int>(
      std::clamp(remaining, Ms::rep{0}, static_cast<Ms::rep>(INT_MAX)));
}

bool has_events(const pollfd& descriptor, short mask)
{
  return (static_cast<unsigned int>(
              static_cast<unsigned short>(descriptor.revents)) &
          static_cast<unsigned int>(static_cast<unsigned short>(mask))) != 0U;
}

ryx::Result<void, std::error_code> write_all(int tty, std::string_view data)
{
  const auto deadline = Steady::now() + IO_TIMEOUT;
  while (!data.empty()) {
    const ssize_t count = ::write(tty, data.data(), data.size());
    if (count > 0) {
      data.remove_prefix(static_cast<std::size_t>(count));
      continue;
    }
    if (count == 0) {
      return ryx::err(terminal_error(TerminalCondition::write_stalled));
    }
    if (auto writable = _retry_write(tty, deadline); !writable) {
      return writable;
    }
  }
  return ryx::ok();
}
}
