#ifndef PLATE_SCENE_COAT_HPP
#define PLATE_SCENE_COAT_HPP

#include "scene/gpu.hpp"
#include "theme/theme.hpp"

#include <array>
#include <ryx/result.hpp>
#include <string_view>

namespace plate {
class Coat final
{
private:
  Texture _surface;
  Texture _paint;
  std::array<float, 4> _finish{};
  Theme _theme;

  void _bake(const Program& surface, const Program& slope);

public:
  [[nodiscard]] ryx::Result<void, GpuError> dye(const Theme& theme);
  [[nodiscard]] bool matches(const Theme& theme) const;
  void attach(int surface_unit, int paint_unit) const;
  void describe(const Program& program, std::string_view name) const;
};
}

#endif
