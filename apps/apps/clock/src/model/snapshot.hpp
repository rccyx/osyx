#ifndef CLOCK_MODEL_SNAPSHOT_HPP
#define CLOCK_MODEL_SNAPSHOT_HPP

#include <chrono>
#include <cstddef>
#include <cstdint>
#include <span>

namespace clock_app {
using Milliseconds = std::chrono::milliseconds;
enum class Mode : std::uint8_t
{
  clock,
  timer,
  stopwatch
};
enum class TimerPhase : std::uint8_t
{
  ready,
  running,
  paused,
  finished
};
enum class Unit : std::uint8_t
{
  hours,
  minutes,
  seconds
};

struct Duration
{
  // NOLINTBEGIN(misc-non-private-member-variables-in-classes)
  int hours{};
  int minutes{25};
  int seconds{};
  // NOLINTEND(misc-non-private-member-variables-in-classes)
  [[nodiscard]] Milliseconds total() const;
  friend bool operator==(const Duration&, const Duration&) = default;
};
struct Lap
{
  Milliseconds split{};
  Milliseconds total{};
  friend bool operator==(const Lap&, const Lap&) = default;
};
struct Snapshot
{
  Mode mode{Mode::clock};
  TimerPhase timer_phase{TimerPhase::ready};
  Duration duration{};
  Unit unit{Unit::minutes};
  Milliseconds timer_initial{};
  Milliseconds remaining{};
  bool stopwatch_running{};
  Milliseconds elapsed{};
  std::span<const Lap> laps;
  std::size_t lap_scroll{};
  std::uint64_t lap_revision{};
};
}
#endif
