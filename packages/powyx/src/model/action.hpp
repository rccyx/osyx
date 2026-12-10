#ifndef POWYX_MODEL_ACTION_HPP
#define POWYX_MODEL_ACTION_HPP

#include <array>
#include <cstddef>
#include <cstdint>

namespace model {

enum class Action : std::uint8_t
{
  lock,
  suspend,
  reboot,
  shutdown,
};

struct ActionSpec
{
  Action action;
  const char* key;
  bool confirmation;
};

inline constexpr std::array ACTIONS{
    ActionSpec{.action = Action::lock,     .key = "lock",     .confirmation = false},
    ActionSpec{.action = Action::suspend,  .key = "suspend",  .confirmation = false},
    ActionSpec{.action = Action::reboot,   .key = "reboot",   .confirmation = true },
    ActionSpec{.action = Action::shutdown, .key = "shutdown", .confirmation = true },
};

[[nodiscard]] constexpr std::size_t index(Action action)
{
  return static_cast<std::size_t>(action);
}

} // namespace model

#endif // POWYX_MODEL_ACTION_HPP
