#ifndef CLOCK_TERMINAL_DEVICE_HPP
#define CLOCK_TERMINAL_DEVICE_HPP

#include "terminal/graphics.hpp"
#include "terminal/input.hpp"
#include "terminal/terminal.hpp"

#include <csignal>
#include <poll.h>
#include <string>
#include <string_view>
#include <termios.h>

namespace clock_app {
struct Terminal::Impl final
{
  friend class Terminal;

private:
  int _tty{-1};
  int _signal_fd{-1};
  termios _original{};
  sigset_t _previous_mask{};
  bool _raw{};
  bool _masked{};
  bool _alternate{};
  bool _input_modes{};
  terminal::Graphics _graphics;
  std::uint32_t _id{};
  terminal::Input _input;
  std::chrono::steady_clock::time_point _pending_at;
  std::vector<Event> _queued;

public:
  Impl() = default;
  ~Impl();
  Impl(const Impl&) = delete;
  Impl& operator=(const Impl&) = delete;
  Impl(Impl&&) = delete;
  Impl& operator=(Impl&&) = delete;

private:
  [[nodiscard]] ryx::Result<void, std::error_code>
  _write(std::string_view data) const;
  [[nodiscard]] ryx::Result<void, std::error_code> _initialize();
  [[nodiscard]] ryx::Result<void, std::error_code> _open();
  [[nodiscard]] ryx::Result<void, std::error_code> _monitor_signals();
  [[nodiscard]] ryx::Result<void, std::error_code> _enter_raw();
  [[nodiscard]] ryx::Result<void, std::error_code> _enable_graphics();
  [[nodiscard]] ryx::Result<void, std::error_code> _probe();
  [[nodiscard]] ryx::Result<std::string, std::error_code> _await_graphics();
  [[nodiscard]] ryx::Result<bool, std::error_code>
  _read_probe(std::string& response,
              std::chrono::steady_clock::time_point deadline);
  [[nodiscard]] ryx::Result<void, std::error_code>
  _receive(pollfd tty, std::vector<Event>& events);
  void _expire_input(std::vector<Event>& events);
  void _feed(std::string_view bytes, std::vector<Event>& events);
  void _read_signals(std::vector<Event>& events) const;
  [[nodiscard]] ryx::Result<void, std::error_code>
  _read_input(std::vector<Event>& events);
};
}

#endif
