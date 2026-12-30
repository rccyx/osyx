#ifndef VOICE_APP_WINDOW_HPP
#define VOICE_APP_WINDOW_HPP

#include "settings/theme.hpp"

#include <QDir>

namespace voice {

struct Settings
{
  QDir recordings;
  osyx::settings::Theme theme;
};

[[nodiscard]] int open_window(const Settings& settings);

}

#endif
