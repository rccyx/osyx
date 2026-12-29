#ifndef VOICE_APP_WINDOW_HPP
#define VOICE_APP_WINDOW_HPP

#include "config/config.hpp"

#include <QDir>

namespace voice {

struct Settings
{
  QDir recordings;
  Theme theme;
};

[[nodiscard]] int open_window(const Settings& settings);

}

#endif
