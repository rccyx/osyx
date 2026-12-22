#ifndef PLATE_APP_SHOW_HPP
#define PLATE_APP_SHOW_HPP

#include "app/app.hpp"
#include "scene/scene.hpp"
#include "terminal/terminal.hpp"
#include "theme/theme.hpp"

#include <functional>

namespace plate {
struct Stage
{
  std::reference_wrapper<Scene> scene;
  std::reference_wrapper<Terminal> terminal;
};

[[nodiscard]] RunOutcome show(Stage stage, Theme theme);
}

#endif
