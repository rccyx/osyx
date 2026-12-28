#include "menu/selection.hpp"

#include "action/action.hpp"

#include <chrono>
#include <optional>

namespace power {

std::optional<Action> Selection::pending() const
{
  return _pending;
}

std::optional<Action> Selection::activate(Action action,
                                          std::chrono::milliseconds now)
{
  expire(now);
  if (!needs_confirmation(action) || _pending == action) {
    _pending.reset();
    return action;
  }
  _pending = action;
  _deadline = now + CONFIRM_TIMEOUT;
  return std::nullopt;
}

void Selection::expire(std::chrono::milliseconds now)
{
  if (_pending && now >= _deadline) {
    _pending.reset();
  }
}

}
