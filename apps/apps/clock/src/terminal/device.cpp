#include "terminal/device.hpp"

#include "terminal/error.hpp"
#include "terminal/io.hpp"
#include "terminal/terminal.hpp"

#include <array>
#include <cerrno>
#include <csignal>
#include <cstdint>
#include <cstdlib>
#include <fcntl.h>
#include <ryx/result.hpp>
#include <string>
#include <string_view>
#include <sys/random.h>
#include <sys/signalfd.h>
#include <sys/types.h>
#include <system_error>
#include <termios.h>
#include <unistd.h>
#include <utility>
#include <vector>

namespace clock_app {
namespace {
using terminal::Steady;
using terminal::terminal_error;
using terminal::TerminalCondition;

[[nodiscard]] std::uint32_t _image_id()
{
  std::uint32_t id{};
  const auto count = ::getrandom(&id, sizeof(id), GRND_NONBLOCK);
  if (std::cmp_not_equal(count, sizeof(id)) || id == 0U) {
    id = static_cast<std::uint32_t>(::getpid()) | 0x80000000U;
  }
  return id;
}
}

Terminal::Impl::~Impl()
{
  if (_alternate) {
    std::string restore{"\x1b[?2026l"};
    _graphics.clear(restore);
    if (_input_modes) {
      restore += "\x1b[?1016l\x1b[?1006l\x1b[?1000l\x1b[<1u";
    }
    restore += "\x1b[?25h\x1b[?1049l\x1b[?r";
    static_cast<void>(_write(restore));
  }
  if (_raw) {
    [[maybe_unused]] const auto restored = ::tcsetattr(_tty, TCSANOW, &_original);
  }
  if (_signal_fd >= 0) {
    ::close(_signal_fd);
  }
  if (_tty >= 0) {
    ::close(_tty);
  }
  if (_masked) {
    static_cast<void>(::sigprocmask(SIG_SETMASK, &_previous_mask, nullptr));
  }
}

ryx::Result<void, std::error_code>
Terminal::Impl::_write(std::string_view data) const
{
  return terminal::write_all(_tty, data);
}

void Terminal::Impl::_feed(std::string_view bytes, std::vector<Event>& events)
{
  _input.feed(bytes, events);
  if (_input.pending()) {
    _pending_at = Steady::now();
  }
}

ryx::Result<void, std::error_code> Terminal::Impl::_initialize()
{
  return _open()
      .and_then([this] { return _monitor_signals(); })
      .and_then([this] { return _enter_raw(); })
      .and_then([this] { return _enable_graphics(); });
}

ryx::Result<void, std::error_code> Terminal::Impl::_open()
{
  const char* tmux = std::getenv("TMUX");
  if (tmux != nullptr && *tmux != '\0') {
    return ryx::err(terminal_error(TerminalCondition::multiplexer));
  }
  if (::isatty(STDIN_FILENO) == 0 || ::isatty(STDOUT_FILENO) == 0) {
    return ryx::err(terminal_error(TerminalCondition::interactive_required));
  }
  _tty = ::open("/dev/tty", O_RDWR | O_NONBLOCK | O_CLOEXEC | O_NOCTTY);
  if (_tty < 0) {
    return ryx::err(std::error_code(errno, std::generic_category()));
  }
  if (::tcgetpgrp(_tty) != ::getpgrp()) {
    return ryx::err(terminal_error(TerminalCondition::foreground_required));
  }
  if (::tcgetattr(_tty, &_original) < 0) {
    return ryx::err(std::error_code(errno, std::generic_category()));
  }
  return ryx::ok();
}

ryx::Result<void, std::error_code> Terminal::Impl::_monitor_signals()
{
  sigset_t mask{};
  ::sigemptyset(&mask);
  constexpr std::array signals{SIGWINCH, SIGINT,  SIGTERM,
                               SIGHUP,   SIGQUIT, SIGTSTP};
  for (const int signal : signals) {
    ::sigaddset(&mask, signal);
  }
  if (::sigprocmask(SIG_BLOCK, &mask, &_previous_mask) < 0) {
    return ryx::err(std::error_code(errno, std::generic_category()));
  }
  _masked = true;
  _signal_fd = ::signalfd(-1, &mask, SFD_NONBLOCK | SFD_CLOEXEC);
  if (_signal_fd < 0) {
    return ryx::err(std::error_code(errno, std::generic_category()));
  }
  return ryx::ok();
}

ryx::Result<void, std::error_code> Terminal::Impl::_enter_raw()
{
  termios attributes = _original;
  ::cfmakeraw(&attributes);
  if (::tcsetattr(_tty, TCSAFLUSH, &attributes) < 0) {
    return ryx::err(std::error_code(errno, std::generic_category()));
  }
  _raw = true;
  return ryx::ok();
}

ryx::Result<void, std::error_code> Terminal::Impl::_enable_graphics()
{
  _id = _image_id();
  _graphics.seed(_id);
  _alternate = true;
  return _write("\x1b[?s\x1b[?1049h\x1b[?6l\x1b[?25l\x1b[0m\x1b[2J\x1b[H")
      .and_then([this] { return _probe(); })
      .and_then([this] {
        _input_modes = true;
        return _write(
            "\x1b[>1u\x1b[?1002l\x1b[?1003l\x1b[?1004l\x1b[?1000h\x1b[?1016h");
      });
}

void Terminal::Impl::_read_signals(std::vector<Event>& events) const
{
  signalfd_siginfo info{};
  while (::read(_signal_fd, &info, sizeof(info)) ==
         static_cast<ssize_t>(sizeof(info)))
  {
    events.push_back({info.ssi_signo == static_cast<std::uint32_t>(SIGWINCH)
                          ? EventKind::resize
                          : EventKind::quit});
  }
}

ryx::Result<void, std::error_code>
Terminal::Impl::_read_input(std::vector<Event>& events)
{
  std::array<char, 4096> bytes{};
  for (int iteration = 0; iteration < 8; ++iteration) {
    const ssize_t count = ::read(_tty, bytes.data(), bytes.size());
    if (count > 0) {
      _feed(std::string_view(bytes.data(), static_cast<std::size_t>(count)),
            events);
      continue;
    }
    if (count == 0) {
      events.push_back({EventKind::quit});
      return ryx::ok();
    }
    if (errno == EINTR) {
      continue;
    }
    if (errno == EAGAIN || errno == EWOULDBLOCK) {
      return ryx::ok();
    }
    return ryx::err(std::error_code(errno, std::generic_category()));
  }
  return ryx::ok();
}

}
