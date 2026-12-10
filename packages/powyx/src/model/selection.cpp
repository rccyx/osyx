#include "model/selection.hpp"

namespace model {

std::optional<Action> Selection::pending() const
{
  return _pending;
}

std::optional<Action> Selection::activate(Action action, std::chrono::milliseconds now)
{
  expire(now);
  if (!ACTIONS.at(index(action)).confirmation || _pending == action) {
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

} // namespace model
