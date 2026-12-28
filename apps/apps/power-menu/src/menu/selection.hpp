#ifndef POWER_MENU_SELECTION_HPP
#define POWER_MENU_SELECTION_HPP

#include "action/action.hpp"

#include <chrono>
#include <optional>

namespace power {

inline constexpr auto CONFIRM_TIMEOUT = std::chrono::milliseconds(3500);

class Selection final
{
private:
  std::optional<Action> _pending;
  std::chrono::milliseconds _deadline{};

public:
  [[nodiscard]] std::optional<Action> pending() const;
  [[nodiscard]] std::optional<Action> activate(Action action,
                                               std::chrono::milliseconds now);
  void expire(std::chrono::milliseconds now);
};

}

#endif
