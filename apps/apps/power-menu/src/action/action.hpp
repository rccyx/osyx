#ifndef POWER_ACTION_ACTION_HPP
#define POWER_ACTION_ACTION_HPP

#include <QString>
#include <array>
#include <cstddef>
#include <cstdint>
#include <optional>

namespace power {

enum class Action : std::uint8_t
{
  lock,
  suspend,
  hibernate,
  reboot,
  shutdown
};

struct ActionSpec
{
  Action action;
  const char* key;
  const char* label;
  bool confirmation;
};

inline constexpr std::array ACTIONS{
    ActionSpec{.action = Action::lock,
               .key = "lock",
               .label = "Lock",
               .confirmation = false},
    ActionSpec{.action = Action::suspend,
               .key = "suspend",
               .label = "Sleep",
               .confirmation = false},
    ActionSpec{.action = Action::hibernate,
               .key = "hibernate",
               .label = "Hibernate",
               .confirmation = false},
    ActionSpec{.action = Action::reboot,
               .key = "reboot",
               .label = "Restart",
               .confirmation = true },
    ActionSpec{.action = Action::shutdown,
               .key = "shutdown",
               .label = "Shut down",
               .confirmation = true },
};

[[nodiscard]] constexpr std::size_t index(Action action)
{
  return static_cast<std::size_t>(action);
}

[[nodiscard]] constexpr bool needs_confirmation(Action action)
{
  return ACTIONS.at(index(action)).confirmation;
}

[[nodiscard]] inline QString key(Action action)
{
  return QString::fromLatin1(ACTIONS.at(index(action)).key);
}

[[nodiscard]] inline std::optional<Action> find_action(const QString& name)
{
  for (const auto& spec : ACTIONS) {
    if (name == QLatin1String(spec.key)) {
      return spec.action;
    }
  }
  return std::nullopt;
}

}

#endif
