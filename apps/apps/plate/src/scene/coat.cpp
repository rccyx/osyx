#include "scene/coat.hpp"

#include "scene/gpu.hpp"
#include "scene/layout.hpp"
#include "scene/shaders.hpp"
#include "theme/theme.hpp"

#include <array>
#include <cmath>
#include <epoxy/gl.h>
#include <format>
#include <ryx/result.hpp>
#include <string_view>

namespace plate {
namespace {
constexpr Area SIDE{.width = 1024, .height = 1024};
constexpr Area DOT{.width = 1, .height = 1};
constexpr std::array<std::string_view, 1> SLOPE{shader("slope")};

std::array<float, 3> _linear(const Color& color)
{
  return {std::pow(color.r, 2.2F), std::pow(color.g, 2.2F),
          std::pow(color.b, 2.2F)};
}
}

void Coat::_bake(const Program& surface, const Program& slope)
{
  Target target;
  Texture finish;
  finish.allocate(DOT, GL_RGBA32F);
  target.bind(finish, DOT);
  surface.use();
  surface.set("side", static_cast<double>(SIDE.width));
  surface.set("asks_finish", 1);
  Program::draw();
  Target::read_values(_finish);

  Texture heights;
  heights.allocate(SIDE, GL_RGBA16F);
  target.bind(heights, SIDE);
  surface.set("asks_finish", 0);
  Program::draw();

  _paint.allocate(SIDE, GL_RGBA16F);
  target.bind(_paint, SIDE);
  surface.set("asks_paint", 1);
  Program::draw();
  _paint.shrink();

  _surface.allocate(SIDE, GL_RGBA16F);
  target.bind(_surface, SIDE);
  heights.attach(0);
  slope.use();
  slope.set("side", static_cast<double>(SIDE.width));
  Program::draw();
  _surface.shrink();
}

ryx::Result<void, GpuError> Coat::dye(const Theme& theme)
{
  _theme = theme;
  const std::array<std::string_view, 5> parts{
      shader("pattern"), "\n#line 1\n", theme.texture, "\n", shader("surface")};
  Program surface;
  Program slope;
  return surface.build(parts)
      .transform_error([&theme](const GpuError& error) {
        return GpuError{
            std::format("{}/texture.glsl, {}", theme.name, error.reason)};
      })
      .and_then([&slope] { return slope.build(SLOPE); })
      .transform([&] { _bake(surface, slope); });
}

bool Coat::matches(const Theme& theme) const
{
  return _theme == theme;
}

void Coat::attach(int surface_unit, int paint_unit) const
{
  _surface.attach(surface_unit);
  _paint.attach(paint_unit);
}

void Coat::describe(const Program& program, std::string_view name) const
{
  const auto field = [name](std::string_view part) {
    return std::format("{}.{}", name, part);
  };
  const auto& [rough, sheen, diffuse, unused] = _finish;
  program.set(field("shade").c_str(), _linear(_theme.shade));
  program.set(field("body").c_str(), _linear(_theme.body));
  program.set(field("accent").c_str(), _linear(_theme.accent));
  program.set(field("rough").c_str(), static_cast<double>(rough));
  program.set(field("sheen").c_str(), static_cast<double>(sheen));
  program.set(field("diffuse").c_str(), static_cast<double>(diffuse));
}
}
