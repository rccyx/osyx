#ifndef PLATE_SCENE_SHADERS_HPP
#define PLATE_SCENE_SHADERS_HPP

#include "assets/shaders.hpp"

#include <algorithm>
#include <string_view>

namespace plate {
[[nodiscard]] consteval std::string_view shader(std::string_view name)
{
  return std::ranges::find(assets::SHADERS, name, &assets::SHADERS_FILE::name)
      ->content;
}
}

#endif
