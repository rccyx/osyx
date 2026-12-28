#ifndef POWER_APP_WINDOW_HPP
#define POWER_APP_WINDOW_HPP

#include "action/action.hpp"

#include <QDir>
#include <optional>

namespace power {

[[nodiscard]] int choose(const QDir& runtime, std::optional<Action>& chosen);

}

#endif
