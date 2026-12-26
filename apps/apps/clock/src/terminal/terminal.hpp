#ifndef CLOCK_TERMINAL_TERMINAL_HPP
#define CLOCK_TERMINAL_TERMINAL_HPP

#include <chrono>
#include <cstdint>
#include <functional>
#include <memory>
#include <ryx/result.hpp>
#include <span>
#include <system_error>
#include <vector>

namespace clock_app {
struct Size
{
  int width{}, height{}, cols{}, rows{};
  friend bool operator==(const Size&, const Size&) = default;
};
enum class EventKind : std::uint8_t
{
  quit,
  resize,
  tab,
  backtab,
  left,
  right,
  up,
  down,
  enter,
  space,
  start,
  pause,
  digit,
  reset,
  lap,
  delete_lap,
  click,
  scroll
};
struct Event
{
  EventKind kind{};
  int value{};
  int x{}, y{};
};
struct Texture
{
  std::uint64_t id{};
  int width{}, height{};
  std::vector<unsigned char> png;
};

struct Placement
{
  std::reference_wrapper<const Texture> texture;
  int x{}, y{};
};

class Terminal final
{
private:
  struct Impl;
  std::unique_ptr<Impl> _impl;

public:
  Terminal();
  ~Terminal();
  Terminal(const Terminal&) = delete;
  Terminal& operator=(const Terminal&) = delete;
  Terminal(Terminal&&) = delete;
  Terminal& operator=(Terminal&&) = delete;
  [[nodiscard]] ryx::Result<void, std::error_code> open();
  [[nodiscard]] ryx::Result<Size, std::error_code> size() const;
  [[nodiscard]] ryx::Result<std::vector<Event>, std::error_code>
  wait(std::chrono::milliseconds timeout);
  [[nodiscard]] ryx::Result<void, std::error_code>
  present(Size size, std::span<const Placement> placements);
};
}
#endif
