#include "terminal/terminal.hpp"

#include "terminal/device.hpp"
#include "terminal/error.hpp"
#include "terminal/io.hpp"

#include <algorithm>
#include <array>
#include <cerrno>
#include <memory>
#include <poll.h>
#include <ryx/result.hpp>
#include <span>
#include <sys/ioctl.h>
#include <system_error>
#include <utility>
#include <vector>

namespace clock_app {
namespace {
using terminal::has_events;
using terminal::Ms;
using terminal::Steady;
using terminal::terminal_error;
using terminal::TerminalCondition;
using terminal::timeout_ms;
constexpr auto ESCAPE_TIMEOUT = Ms{80};
}

Terminal::Terminal() = default;
Terminal::~Terminal() = default;

ryx::Result<void, std::error_code> Terminal::open()
{
  if (_impl) {
    return ryx::err(terminal_error(TerminalCondition::already_open));
  }
  auto terminal = std::make_unique<Impl>();
  return terminal->_initialize().transform([&] { _impl = std::move(terminal); });
}

ryx::Result<Size, std::error_code> Terminal::size() const
{
  winsize dimensions{};
  if (!_impl) {
    return ryx::err(terminal_error(TerminalCondition::not_open));
  }
  if (::ioctl(_impl->_tty, TIOCGWINSZ, &dimensions) < 0) {
    return ryx::err(std::error_code(errno, std::generic_category()));
  }
  if (dimensions.ws_xpixel == 0U || dimensions.ws_ypixel == 0U ||
      dimensions.ws_col == 0U || dimensions.ws_row == 0U)
  {
    return ryx::err(terminal_error(TerminalCondition::missing_dimensions));
  }
  return ryx::ok(Size{.width = dimensions.ws_xpixel,
                      .height = dimensions.ws_ypixel,
                      .cols = dimensions.ws_col,
                      .rows = dimensions.ws_row});
}

ryx::Result<std::vector<Event>, std::error_code> Terminal::wait(Ms timeout)
{
  if (!_impl) {
    return ryx::err(terminal_error(TerminalCondition::not_open));
  }
  std::vector<Event> events = std::move(_impl->_queued);
  _impl->_queued.clear();
  if (!events.empty()) {
    return ryx::ok(std::move(events));
  }
  const auto deadline = Steady::now() + std::max(timeout, Ms::zero());
  const auto poll_deadline =
      _impl->_input.pending()
          ? std::min(deadline, _impl->_pending_at + ESCAPE_TIMEOUT)
          : deadline;
  std::array descriptors{
      pollfd{.fd = _impl->_tty,       .events = POLLIN, .revents = 0},
      pollfd{.fd = _impl->_signal_fd, .events = POLLIN, .revents = 0}
  };
  int ready{};
  do {
    ready =
        ::poll(descriptors.data(), descriptors.size(), timeout_ms(poll_deadline));
  } while (ready < 0 && errno == EINTR && Steady::now() < poll_deadline);
  if (ready < 0 && errno != EINTR) {
    return ryx::err(std::error_code(errno, std::generic_category()));
  }
  if (has_events(descriptors[1], POLLIN)) {
    _impl->_read_signals(events);
  }
  if (auto received = _impl->_receive(descriptors[0], events); !received) {
    return ryx::err(received.error());
  }
  _impl->_expire_input(events);
  return ryx::ok(std::move(events));
}

void Terminal::Impl::_expire_input(std::vector<Event>& events)
{
  if (_input.pending() && Steady::now() >= _pending_at + ESCAPE_TIMEOUT) {
    _input.expire(events);
  }
}

ryx::Result<void, std::error_code>
Terminal::Impl::_receive(pollfd tty, std::vector<Event>& events)
{
  if (has_events(tty, POLLHUP | POLLERR | POLLNVAL)) {
    events.push_back({EventKind::quit});
    return ryx::ok();
  }
  if (has_events(tty, POLLIN)) {
    return _read_input(events);
  }
  return ryx::ok();
}

ryx::Result<void, std::error_code>
Terminal::present(Size size, std::span<const Placement> placements)
{
  if (!_impl) {
    return ryx::err(terminal_error(TerminalCondition::not_open));
  }
  if (size.cols <= 0 || size.rows <= 0 || size.width < size.cols ||
      size.height < size.rows)
  {
    return ryx::err(terminal_error(TerminalCondition::invalid_image));
  }
  return _impl->_write(_impl->_graphics.frame(size, placements));
}

}
