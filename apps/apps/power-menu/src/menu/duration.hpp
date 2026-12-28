#ifndef POWER_MENU_DURATION_HPP
#define POWER_MENU_DURATION_HPP

#include <QString>
#include <QtTypes>
#include <algorithm>
#include <cstdint>
#include <optional>

namespace power {

enum class Unit : std::uint8_t
{
  hours,
  minutes,
  seconds
};

struct Digits
{
  Unit unit;
  int value;
};

struct Duration
{
  int total{};

  [[nodiscard]] constexpr int hours() const
  {
    return total / 3600;
  }
  [[nodiscard]] constexpr int minutes() const
  {
    return (total / 60) % 60;
  }
  [[nodiscard]] constexpr int seconds() const
  {
    return total % 60;
  }
  [[nodiscard]] constexpr std::optional<Duration> with(Digits digits) const
  {
    const auto [unit, value] = digits;
    if (value < 0 || value >= (unit == Unit::hours ? 24 : 60)) {
      return std::nullopt;
    }
    switch (unit) {
      case Unit::hours:
        return Duration{(value * 3600) + (total % 3600)};
      case Unit::minutes:
        return Duration{(hours() * 3600) + (value * 60) + seconds()};
      case Unit::seconds:
        return Duration{total - seconds() + value};
    }
    return std::nullopt;
  }
};

[[nodiscard]] inline QString elapsed_text(qint64 started, qint64 now)
{
  const auto span = started > 0 ? std::max<qint64>(0, now - started) : 0;
  const auto hours = span / 3600;
  return (hours > 0 ? QString::number(hours) + "h " : QString{}) +
         QString::number((span / 60) % 60) + "m " + QString::number(span % 60) +
         "s";
}

}

#endif
