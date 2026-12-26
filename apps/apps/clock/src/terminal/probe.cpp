#include "terminal/device.hpp"
#include "terminal/error.hpp"
#include "terminal/graphics.hpp"
#include "terminal/io.hpp"
#include "terminal/terminal.hpp"

#include <algorithm>
#include <array>
#include <cerrno>
#include <cstddef>
#include <poll.h>
#include <ryx/result.hpp>
#include <span>
#include <string>
#include <string_view>
#include <system_error>
#include <unistd.h>
#include <utility>

namespace clock_app {
namespace {
using terminal::has_events;
using terminal::Ms;
using terminal::Steady;
using terminal::terminal_error;
using terminal::TerminalCondition;
using terminal::timeout_ms;

ryx::Result<bool, std::error_code> _graphics_status(std::string_view reply,
                                                    std::string_view prefix)
{
  const auto start = reply.find(prefix);
  if (start == std::string_view::npos) {
    return ryx::ok(false);
  }
  const auto end = reply.find("\x1b\\", start + prefix.size());
  if (end == std::string_view::npos) {
    return ryx::ok(false);
  }
  const auto status =
      reply.substr(start + prefix.size(), end - start - prefix.size());
  if (status != "OK") {
    return ryx::err(terminal_error(TerminalCondition::graphics_rejected));
  }
  return ryx::ok(true);
}

bool _device_answered(std::string_view reply, std::string_view prefix)
{
  const auto device = reply.find("\x1b[?");
  return device != std::string_view::npos &&
         reply.find('c', device) != std::string_view::npos &&
         !reply.contains(prefix);
}

ryx::Result<int, std::error_code> _poll_reply(std::span<pollfd> descriptors,
                                              Steady::time_point deadline)
{
  int ready{};
  do {
    ready = ::poll(descriptors.data(), descriptors.size(), timeout_ms(deadline));
  } while (ready < 0 && errno == EINTR && Steady::now() < deadline);
  if (ready < 0 && errno != EINTR) {
    return ryx::err(std::error_code(errno, std::generic_category()));
  }
  return ryx::ok(std::max(ready, 0));
}

ryx::Result<std::string_view, std::error_code> _read_reply(int tty,
                                                           std::span<char> buffer)
{
  const auto count = ::read(tty, buffer.data(), buffer.size());
  if (count >= 0) {
    return ryx::ok(
        std::string_view(buffer.data(), static_cast<std::size_t>(count)));
  }
  const auto reason = errno;
  if (reason == EINTR || reason == EAGAIN || reason == EWOULDBLOCK) {
    return ryx::ok(std::string_view{});
  }
  return ryx::err(std::error_code(reason, std::generic_category()));
}
}

ryx::Result<void, std::error_code> Terminal::Impl::_probe()
{
  return _write(terminal::graphics_query(_id))
      .and_then([this] { return _await_graphics(); })
      .transform([this](std::string_view response) { _feed(response, _queued); });
}

ryx::Result<std::string, std::error_code> Terminal::Impl::_await_graphics()
{
  const std::string prefix = "\x1b_Gi=" + std::to_string(_id) + ";";
  const auto deadline = Steady::now() + Ms{500};
  std::string response;
  while (response.size() < 16'384U) {
    const auto ready = _read_probe(response, deadline);
    if (!ready) {
      return ryx::err(ready.error());
    }
    if (!*ready || _device_answered(response, prefix)) {
      break;
    }
    const auto status = _graphics_status(response, prefix);
    if (!status) {
      return ryx::err(status.error());
    }
    if (*status) {
      return ryx::ok(std::move(response));
    }
  }
  return ryx::err(terminal_error(TerminalCondition::graphics_unavailable));
}

ryx::Result<bool, std::error_code>
Terminal::Impl::_read_probe(std::string& response, Steady::time_point deadline)
{
  if (Steady::now() >= deadline) {
    return ryx::ok(false);
  }
  std::array descriptors{
      pollfd{.fd = _tty,       .events = POLLIN, .revents = 0},
      pollfd{.fd = _signal_fd, .events = POLLIN, .revents = 0}
  };
  const auto ready = _poll_reply(descriptors, deadline);
  if (!ready) {
    return ryx::err(ready.error());
  }
  if (*ready == 0 || has_events(descriptors[0], POLLERR | POLLHUP | POLLNVAL)) {
    return ryx::ok(false);
  }
  if (has_events(descriptors[1], POLLIN)) {
    _read_signals(_queued);
    if (std::ranges::any_of(
            _queued,
            [](const Event& event) { return event.kind == EventKind::quit; }))
    {
      return ryx::err(terminal_error(TerminalCondition::interrupted));
    }
  }
  if (!has_events(descriptors[0], POLLIN)) {
    return ryx::ok(true);
  }
  std::array<char, 4096> bytes{};
  return _read_reply(_tty, bytes).transform([&response](std::string_view reply) {
    if (!reply.empty()) {
      response.append(reply);
    }
    return true;
  });
}
}
