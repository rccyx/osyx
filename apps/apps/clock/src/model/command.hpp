#ifndef CLOCK_MODEL_COMMAND_HPP
#define CLOCK_MODEL_COMMAND_HPP

#include "model/snapshot.hpp"

#include <cstddef>
#include <cstdint>
#include <optional>
#include <variant>

namespace clock_app {
enum class Control : std::uint8_t
{
  toggle,
  reset,
  record_lap,
  delete_lap
};

struct CycleMode
{
  int direction;
};
struct CycleUnit
{
  int direction;
};
struct StepUnit
{
  int direction{};
  std::optional<Unit> unit = std::nullopt;
};
struct Digit
{
  int value;
};
struct Preset
{
  int seconds;
};
struct SelectLap
{
  std::size_t offset;
};
struct ScrollLaps
{
  int direction;
};

using Command = std::variant<Mode, Unit, Control, CycleMode, CycleUnit, StepUnit,
                             Digit, Preset, SelectLap, ScrollLaps>;
}

#endif
