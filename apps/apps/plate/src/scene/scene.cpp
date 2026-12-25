#include "scene/scene.hpp"

#include "scene/card.hpp"
#include "scene/gpu.hpp"
#include "scene/layout.hpp"
#include "scene/logo.hpp"
#include "scene/shaders.hpp"
#include "theme/theme.hpp"

#include <algorithm>
#include <array>
#include <cmath>
#include <cstddef>
#include <epoxy/gl.h>
#include <fontconfig/fontconfig.h>
#include <ryx/result.hpp>
#include <span>
#include <string_view>
#include <vector>

namespace plate {
namespace {
constexpr std::array<std::string_view, 1> BADGE{shader("badge")};
constexpr std::array<std::string_view, 1> CARD{shader("card")};
constexpr double FADE_SECONDS = 0.45;
constexpr double MELT_SECONDS = 0.35;
constexpr double SHINE_EVERY = 6.0;
constexpr double SHINE_SECONDS = 2.4;
constexpr double BARS_TOP = 296.0;
constexpr double BARS_HEIGHT = 66.0;
constexpr std::size_t MOST_BARS = 128;
constexpr std::size_t MOST_IN_A_ROW = 48;

std::vector<float> _merge(std::span<const float> levels)
{
  const auto group =
      std::max<std::size_t>(1, (levels.size() + MOST_BARS - 1) / MOST_BARS);
  std::vector<float> merged((levels.size() + group - 1) / group);
  for (std::size_t index = 0; index < levels.size(); ++index) {
    const auto first = index - (index % group);
    const auto members = std::min(group, levels.size() - first);
    merged.at(index / group) += levels[index] / static_cast<float>(members);
  }
  return merged;
}

Area _size(const Box& box)
{
  return {.width = box.width, .height = box.height};
}

double _ease(double value)
{
  const auto t = std::clamp(value, 0.0, 1.0);
  return t * t * (3.0 - (2.0 * t));
}

double _shine(double seconds)
{
  return std::fmod(seconds, SHINE_EVERY) / SHINE_SECONDS;
}

std::array<float, 3> _channels(const Color& color)
{
  return {color.r, color.g, color.b};
}

void _pose(const Program& badge, double seconds)
{
  const auto turn = (seconds * 0.70) - 1.75;
  const auto yaw = turn - (0.25 * std::sin(2.0 * turn));
  const auto tilt = 0.045 * std::sin(seconds * 0.9);
  const auto a = static_cast<float>(std::cos(yaw));
  const auto b = static_cast<float>(std::sin(yaw));
  const auto c = static_cast<float>(std::cos(tilt));
  const auto d = static_cast<float>(std::sin(tilt));
  badge.set("world", std::array{a, 0.0F, -b, b * d, c, a * d, b * c, -d, a * c});
  badge.set("lift", 0.045 * std::sin(seconds * 1.4));
  badge.set("sweep", -2.6 + (1.4 * std::sin(seconds * 0.55)));
}
}

bool text_moves(double seconds)
{
  return seconds < FADE_SECONDS + 0.2 ||
         (seconds >= SHINE_EVERY && _shine(seconds) < 1.2);
}

ryx::Result<void, GpuError> Scene::open()
{
  ::FcInit();
  return _context.open()
      .and_then([this] { return _badge.build(BADGE); })
      .and_then([this] { return _card.build(CARD); })
      .and_then([this] { return measure_logo(_outline); });
}

ryx::Result<void, GpuError> Scene::_wear(const Theme& theme)
{
  auto& fresh = _coats.at(1 - _worn);
  return fresh.dye(theme).transform([this] {
    _worn = 1 - _worn;
    _badge.use();
    _badge.set("outline", 0);
    _badge.set("surface_now", 1);
    _badge.set("surface_before", 2);
    _badge.set("paint_now", 3);
    _badge.set("paint_before", 4);
    _coats.at(_worn).describe(_badge, "now");
    _coats.at(1 - _worn).describe(_badge, "before");
  });
}

ryx::Result<void, GpuError> Scene::prepare(const Card& card, double seconds)
{
  const auto first = _outline.id() != 0 && _text.id() == 0;
  if (_coats.at(_worn).matches(card.theme)) {
    _arrange(card);
    return ryx::ok();
  }
  return _wear(card.theme).transform([&] {
    _changed_at = first ? NEVER : seconds;
    _arrange(card);
  });
}

void Scene::_arrange(const Card& card)
{
  _layout = card.layout;
  _badge_canvas.resize(_size(_layout.badge));
  _card_canvas.resize(_size(_layout.card));
  _bars_canvas.resize(_size(bars()));
  _text.load_pixels(_size(_layout.card), draw_card(card));
  _badge.use();
  _badge.set("center", std::array{static_cast<float>(_layout.center_x),
                                  static_cast<float>(_layout.center_y)});
  _badge.set("unit", _layout.unit);
  _badge.set("mirror", _layout.mirrored ? 0.34 : 0.0);
  _card.use();
  _card.set("body_color", _channels(card.theme.body));
  _card.set("accent_color", _channels(card.theme.accent));
  _card.set("unit", _layout.scale);
}

void Scene::draw_badge(double seconds, std::span<std::byte> pixels)
{
  _badge_canvas.bind();
  _outline.attach(0);
  _coats.at(_worn).attach(1, 3);
  _coats.at(1 - _worn).attach(2, 4);
  _badge.use();
  _pose(_badge, seconds);
  _badge.set("melt", _ease((seconds - _changed_at) / MELT_SECONDS));
  _badge.set("shown", _ease(seconds / FADE_SECONDS));
  Program::draw();
  _badge_canvas.copy_to(pixels);
}

void Scene::finish()
{
  glFinish();
}

Box Scene::bars() const
{
  const auto& card = _layout.card;
  return {.x = card.x,
          .y = card.y + static_cast<int>(std::lround(BARS_TOP * _layout.scale)),
          .width = card.width,
          .height = static_cast<int>(std::ceil(BARS_HEIGHT * _layout.scale))};
}

void Scene::_light_text(double seconds)
{
  _text.attach(0);
  _card.use();
  _card.set("size", std::array{static_cast<float>(_layout.card.width),
                               static_cast<float>(_layout.card.height)});
  _card.set("shown", _ease(seconds / FADE_SECONDS));
  _card.set("shine",
            seconds < SHINE_EVERY ? -1.0 : (_shine(seconds) * 1.3) - 0.15);
}

void Scene::draw_text(double seconds, std::span<std::byte> pixels)
{
  _card_canvas.bind();
  _light_text(seconds);
  _card.set("offset", std::array{0.0F, 0.0F});
  _card.set("count", 0);
  Program::draw();
  _card_canvas.copy_to(pixels);
}

void Scene::draw_bars(const Bars& bars_now, std::span<std::byte> pixels)
{
  const auto& [seconds, levels] = bars_now;
  const auto box = bars();
  const std::array at{0.0F, static_cast<float>(box.y - _layout.card.y)};
  const auto merged = _merge(levels);
  _bars_canvas.bind();
  _light_text(seconds);
  _card.set("offset", at);
  _card.set("bars_at", at);
  _card.set("bars_size", std::array{static_cast<float>(box.width),
                                    static_cast<float>(box.height)});
  _card.set("count", static_cast<int>(merged.size()));
  _card.set("rows", merged.size() > MOST_IN_A_ROW ? 2 : 1);
  _card.set_each("levels", merged);
  Program::draw();
  _bars_canvas.copy_to(pixels);
}
}
