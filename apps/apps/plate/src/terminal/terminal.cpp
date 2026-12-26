#include "terminal/terminal.hpp"

#include "scene/layout.hpp"
#include "terminal/input.hpp"

#include <algorithm>
#include <array>
#include <cerrno>
#include <chrono>
#include <csignal>
#include <cstddef>
#include <ctime>
#include <expected>
#include <fcntl.h>
#include <format>
#include <iterator>
#include <poll.h>
#include <ryx/result.hpp>
#include <span>
#include <string>
#include <string_view>
#include <sys/ioctl.h>
#include <sys/signalfd.h>
#include <system_error>
#include <termios.h>
#include <unistd.h>
#include <utility>
#include <vector>

namespace plate {
namespace {
constexpr std::string_view ENTER = "\x1b[?1049h\x1b[?25l\x1b[2J";
constexpr std::string_view LEAVE =
    "\x1b[?2026l\x1b_Ga=d,d=A,q=2\x1b\\\x1b[?25h"
    "\x1b[?1049l";
constexpr std::string_view ASK_TO_ANSWER = "\x1b[c";
constexpr std::string_view BEGIN = "\x1b[?2026h";
constexpr std::string_view END = "\x1b[?2026l";
constexpr unsigned int HANGUP = POLLHUP | POLLERR;
constexpr int WRITE_TIMEOUT_MS = 2000;
constexpr auto LEAVE_TIMEOUT = std::chrono::seconds(1);

std::unexpected<std::error_code> _failed()
{
  return ryx::err(std::error_code(errno, std::generic_category()));
}

timespec _timespec(std::chrono::nanoseconds limit)
{
  const auto seconds = std::chrono::floor<std::chrono::seconds>(limit);
  return {.tv_sec = seconds.count(), .tv_nsec = (limit - seconds).count()};
}

unsigned int _bits(std::string_view chunk)
{
  unsigned int bits = 0;
  for (std::size_t index = 0; index < 3; ++index) {
    const auto byte =
        index < chunk.size() ? static_cast<unsigned char>(chunk.at(index)) : 0U;
    bits = (bits << 8U) | byte;
  }
  return bits;
}

std::string _base64(std::string_view text)
{
  constexpr std::string_view letters =
      "ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/";
  std::string encoded;
  for (std::size_t at = 0; at < text.size(); at += 3) {
    const auto chunk = text.substr(at, 3);
    const auto bits = _bits(chunk);
    for (std::size_t index = 0; index < 4; ++index) {
      const auto letter = (bits >> (18U - (6U * index))) & 63U;
      encoded += index <= chunk.size() ? letters.at(letter) : '=';
    }
  }
  return encoded;
}
}

Terminal::~Terminal()
{
  if (_raw) {
    _leave();
    static_cast<void>(::tcsetattr(_tty, TCSAFLUSH, &_original));
  }
  if (_signals >= 0) {
    ::close(_signals);
    static_cast<void>(::sigprocmask(SIG_SETMASK, &_previous_mask, nullptr));
  }
  if (_tty >= 0) {
    ::close(_tty);
  }
}

void Terminal::_leave()
{
  _output = LEAVE;
  _output += ASK_TO_ANSWER;
  if (!flush()) {
    return;
  }
  const auto deadline = std::chrono::steady_clock::now() + LEAVE_TIMEOUT;
  auto settled = false;
  while (!settled && !_gone) {
    const auto left = deadline - std::chrono::steady_clock::now();
    if (left <= std::chrono::nanoseconds::zero()) {
      return;
    }
    settled = std::ranges::contains(wait(left), Event::settled);
  }
}

Terminal::Outcome Terminal::open()
{
  _tty = ::open("/dev/tty", O_RDWR | O_NONBLOCK | O_CLOEXEC | O_NOCTTY);
  if (_tty < 0 || ::isatty(STDOUT_FILENO) == 0) {
    return ryx::err(
        std::make_error_code(std::errc::inappropriate_io_control_operation));
  }
  return _watch_signals().and_then([this] { return _take_over(); });
}

Terminal::Outcome Terminal::_watch_signals()
{
  sigset_t mask{};
  ::sigemptyset(&mask);
  for (const int signal : {SIGWINCH, SIGINT, SIGTERM, SIGHUP, SIGQUIT}) {
    ::sigaddset(&mask, signal);
  }
  if (::sigprocmask(SIG_BLOCK, &mask, &_previous_mask) < 0) {
    return _failed();
  }
  _signals = ::signalfd(-1, &mask, SFD_NONBLOCK | SFD_CLOEXEC);
  if (_signals < 0) {
    return _failed();
  }
  return ryx::ok();
}

Terminal::Outcome Terminal::_take_over()
{
  if (::tcgetattr(_tty, &_original) < 0) {
    return _failed();
  }
  auto raw = _original;
  ::cfmakeraw(&raw);
  if (::tcsetattr(_tty, TCSAFLUSH, &raw) < 0) {
    return _failed();
  }
  _raw = true;
  _measure();
  _output = ENTER;
  return flush();
}

void Terminal::_measure()
{
  if (::ioctl(_tty, TIOCGWINSZ, &_window) < 0) {
    _window = {};
  }
}

Area Terminal::size() const
{
  return {.width = _window.ws_xpixel, .height = _window.ws_ypixel};
}

void Terminal::_read_signals()
{
  signalfd_siginfo signal{};
  while (::read(_signals, &signal, sizeof(signal)) > 0) {
    if (std::cmp_equal(signal.ssi_signo, SIGWINCH)) {
      _measure();
      _events.push_back(Event::resize);
      continue;
    }
    _events.push_back(Event::quit);
  }
}

void Terminal::_read_keys()
{
  std::array<char, 1024> bytes{};
  const auto size = ::read(_tty, bytes.data(), bytes.size());
  if (size > 0) {
    _input.feed({bytes.data(), static_cast<std::size_t>(size)}, _events);
  }
}

std::span<const Event> Terminal::wait(std::chrono::nanoseconds limit)
{
  std::array watched{
      pollfd{.fd = _tty,     .events = POLLIN, .revents = 0},
      pollfd{.fd = _signals, .events = POLLIN, .revents = 0}
  };
  _events.clear();
  const auto patience = _timespec(limit);
  if (::ppoll(watched.data(), watched.size(), &patience, nullptr) <= 0) {
    return _events;
  }
  if ((static_cast<unsigned int>(watched.at(0).revents) & HANGUP) != 0) {
    _gone = true;
    _events.push_back(Event::quit);
    return _events;
  }
  _read_signals();
  _read_keys();
  return _events;
}

void Terminal::_place(const Picture& picture, std::string_view path)
{
  const auto& box = picture.box;
  const auto cell_width =
      std::max(1, _window.ws_xpixel / std::max<int>(1, _window.ws_col));
  const auto cell_height =
      std::max(1, _window.ws_ypixel / std::max<int>(1, _window.ws_row));
  const auto id = ((static_cast<unsigned int>(::getpid()) & 0xffffU) << 16U) |
                  (_count & 0xffffU);
  std::format_to(std::back_inserter(_output),
                 "\x1b[{};{}H\x1b_Ga=T,f=32,t=f,s={},v={},i={},p=1,C=1,X={},Y={};"
                 "{}\x1b\\",
                 (box.y / cell_height) + 1, (box.x / cell_width) + 1, box.width,
                 box.height, id, box.x % cell_width, box.y % cell_height,
                 _base64(path));
  auto& shown = _shown.at(static_cast<std::size_t>(picture.layer));
  if (shown != 0) {
    std::format_to(std::back_inserter(_output), "\x1b_Ga=d,d=I,i={},q=2\x1b\\",
                   shown);
  }
  shown = id;
}

Terminal::Outcome Terminal::show(const Picture& picture, const Paint& paint)
{
  ++_count;
  const auto bytes = static_cast<std::size_t>(picture.box.width) *
                     static_cast<std::size_t>(picture.box.height) * 4;
  auto& memory = _memory.at(static_cast<std::size_t>(picture.layer));
  return memory.hold(bytes).transform([&](std::span<std::byte> pixels) {
    paint(pixels);
    _place(picture, memory.path());
  });
}

Terminal::Outcome Terminal::flush()
{
  _output.insert(0, BEGIN);
  _output += END;
  std::string_view left = _output;
  while (!left.empty()) {
    const auto written = ::write(_tty, left.data(), left.size());
    if (written > 0) {
      left.remove_prefix(static_cast<std::size_t>(written));
      continue;
    }
    if (errno != EAGAIN && errno != EINTR) {
      return _failed();
    }
    pollfd ready{.fd = _tty, .events = POLLOUT, .revents = 0};
    if (::poll(&ready, 1, WRITE_TIMEOUT_MS) == 0) {
      return ryx::err(std::make_error_code(std::errc::timed_out));
    }
  }
  _output.clear();
  return ryx::ok();
}

void Terminal::clear()
{
  _output += "\x1b_Ga=d,d=A,q=2\x1b\\\x1b[2J";
  _shown = {};
}
}
