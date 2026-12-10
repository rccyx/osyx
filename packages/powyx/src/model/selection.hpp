#ifndef POWYX_MODEL_SELECTION_HPP
#define POWYX_MODEL_SELECTION_HPP

#include "model/action.hpp"

#include <chrono>
#include <optional>

namespace model {

inline constexpr auto CONFIRM_TIMEOUT = std::chrono::milliseconds(3500);

class Selection
{
private:
  std::optional<Action> _pending;
  std::chrono::milliseconds _deadline{};

public:
  [[nodiscard]] std::optional<Action> pending() const;
  [[nodiscard]] std::optional<Action> activate(Action action, std::chrono::milliseconds now);
  void expire(std::chrono::milliseconds now);
};

} // namespace model

#endif // POWYX_MODEL_SELECTION_HPP
