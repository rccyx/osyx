#ifndef WARDEN_SCREEN_HYPRLAND_HPP
#define WARDEN_SCREEN_HYPRLAND_HPP

#include "screen/view.hpp"

#include <QString>

namespace warden::screen {

[[nodiscard]] View ask_hyprland(const QString& socket);

[[nodiscard]] View look();

[[nodiscard]] bool find_hyprland();

}

#endif
