#ifndef PLATE_TERMINAL_TERMINAL_HPP
#define PLATE_TERMINAL_TERMINAL_HPP

#include "scene/layout.hpp"
#include "terminal/input.hpp"
#include "terminal/memory.hpp"

#include <array>
#include <chrono>
#include <csignal>
#include <cstddef>
#include <cstdint>
#include <functional>
#include <ryx/result.hpp>
#include <span>
#include <string>
#include <string_view>
#include <sys/ioctl.h>
#include <system_error>
#include <termios.h>
#include <vector>

namespace plate {
enum class Layer : std::uint8_t
{
  badge,
  card,
  bars
};

struct Picture
{
  Layer layer{};
  Box box;
};

class Terminal final
{
private:
  using Paint = std::function<void(std::span<std::byte>)>;
  using Outcome = ryx::Result<void, std::error_code>;

  termios _original{};
  sigset_t _previous_mask{};
  int _tty{-1};
  int _signals{-1};
  bool _raw{};
  bool _gone{};
  winsize _window{};
  Input _input;
  std::vector<Event> _events;
  std::string _output;
  std::array<unsigned int, 3> _shown{};
  std::array<Memory, 3> _memory;
  unsigned int _count{};

  [[nodiscard]] Outcome _watch_signals();
  [[nodiscard]] Outcome _take_over();
  void _measure();
  void _read_signals();
  void _read_keys();
  void _leave();
  void _place(const Picture& picture, std::string_view path);

public:
  Terminal() = default;
  Terminal(const Terminal&) = delete;
  Terminal& operator=(const Terminal&) = delete;
  Terminal(Terminal&&) = delete;
  Terminal& operator=(Terminal&&) = delete;
  ~Terminal();

  [[nodiscard]] Outcome open();
  [[nodiscard]] Area size() const;
  [[nodiscard]] std::span<const Event> wait(std::chrono::nanoseconds limit);
  [[nodiscard]] Outcome show(const Picture& picture, const Paint& paint);
  [[nodiscard]] Outcome flush();
  void clear();
};
}

#endif
