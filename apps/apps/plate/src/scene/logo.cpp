#include "scene/logo.hpp"

#include "assets/logo.hpp"
#include "scene/gpu.hpp"
#include "scene/layout.hpp"
#include "scene/outline.hpp"
#include "scene/shaders.hpp"

#include <array>
#include <cstddef>
#include <epoxy/gl.h>
#include <ryx/result.hpp>
#include <span>
#include <string_view>
#include <vector>

namespace plate {
namespace {
constexpr Area SIDE{.width = 640, .height = 640};
constexpr std::size_t SEGMENTS_PER_ROW = 64;
constexpr std::array<std::string_view, 1> FIELD{shader("field")};
constexpr std::array<std::string_view, 1> SMOOTH{shader("smooth")};

void _load(Texture& texture, std::span<const Segment> segments)
{
  const auto rows = (segments.size() + SEGMENTS_PER_ROW - 1) / SEGMENTS_PER_ROW;
  std::vector<float> values;
  values.reserve(rows * SEGMENTS_PER_ROW * 4);
  for (const auto& segment : segments) {
    values.insert(values.end(), segment.begin(), segment.end());
  }
  values.resize(rows * SEGMENTS_PER_ROW * 4);
  texture.load_segments({.width = static_cast<int>(SEGMENTS_PER_ROW),
                         .height = static_cast<int>(rows)},
                        values);
}

ryx::Result<void, GpuError> _draw_field(Texture& field,
                                        std::span<const Segment> segments)
{
  Program program;
  return program.build(FIELD).transform([&] {
    Texture lines;
    Target target;
    _load(lines, segments);
    field.allocate(SIDE, GL_R32F);
    target.bind(field, SIDE);
    lines.attach(0);
    program.use();
    program.set("count", static_cast<int>(segments.size()));
    program.set("side", static_cast<double>(SIDE.width));
    Program::draw();
  });
}

ryx::Result<void, GpuError> _smooth(const Texture& field, Texture& outline)
{
  Program program;
  return program.build(SMOOTH).transform([&] {
    Target target;
    outline.allocate(SIDE, GL_RGBA16F);
    target.bind(outline, SIDE);
    field.attach(0);
    program.use();
    Program::draw();
  });
}
}

ryx::Result<void, GpuError> measure_logo(Texture& outline)
{
  const auto segments = trace_outline(assets::LOGO.front().content);
  if (segments.empty()) {
    return ryx::err(GpuError{"the logo has no outline"});
  }
  Texture field;
  return _draw_field(field, segments).and_then([&] {
    return _smooth(field, outline);
  });
}
}
