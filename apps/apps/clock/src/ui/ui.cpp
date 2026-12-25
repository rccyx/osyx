#include "ui/ui.hpp"

#include "model/command.hpp"
#include "model/snapshot.hpp"
#include "terminal/terminal.hpp"
#include "ui/canvas.hpp"
#include "ui/drawing.hpp"

#include <algorithm>
#include <array>
#include <cstddef>
#include <fontconfig/fontconfig.h>
#include <memory>
#include <optional>
#include <ryx/result.hpp>
#include <span>
#include <string_view>
#include <system_error>
#include <utility>
#include <variant>
#include <vector>

namespace clock_app {
namespace {

using ui::Align;
using ui::Canvas;
using ui::Hit;
using ui::TextStyle;

void _draw_nav(const ui::Drawing& drawing)
{
  auto& canvas = drawing.canvas.get();
  const auto& frame = drawing.frame;
  const auto& theme = drawing.theme;
  const auto& state = drawing.state;
  auto& hits = drawing.hits.get();
  const auto mode = state.mode;
  constexpr std::array<std::string_view, 3> labels{"Clock", "Timer", "Stopwatch"};
  const auto scale = frame.scale;
  const auto sep = 120.0 * scale;
  const auto baseline = frame.nav_baseline;
  for (std::size_t i = 0; i < labels.size(); ++i) {
    const auto active = static_cast<std::size_t>(mode) == i;
    const auto x = (frame.width / 2.0) + ((static_cast<double>(i) - 1.0) * sep);
    const auto style = TextStyle{.size = 12.0 * scale,
                                 .color = active ? theme.accent : theme.muted,
                                 .opacity = active ? 1.0 : 0.65,
                                 .spacing = 0.0,
                                 .weight = active ? 500 : 400};
    canvas.text(
        labels.at(i),
        {.x = x, .baseline = baseline, .style = style, .align = Align::center});
    if (active) {
      const auto underline =
          std::min(27.0 * scale, canvas.measure(labels.at(i), style).width);
      canvas.line({
          .from = {.x = x - (underline / 2.0), .y = baseline + (8.0 * scale)},
          .to = {.x = x + (underline / 2.0), .y = baseline + (8.0 * scale)},
          .thickness = 1.8 * scale,
          .color = theme.accent
      });
    }
    hits.push_back(Hit{
        .region = {.x = x - (sep / 2.0),
                   .y = baseline - (16.0 * scale),
                   .width = sep,
                   .height = 26.0 * scale},
        .click = static_cast<Mode>(i)
    });
  }
}

}

struct Renderer::Impl final
{
  std::optional<Canvas> canvas;
  std::vector<Hit> hits;
};

Renderer::Renderer()
    : _impl(std::make_unique<Impl>())
{
}
Renderer::~Renderer() = default;

ryx::Result<std::span<const Placement>, std::error_code>
Renderer::render(const RenderRequest& request)
{
  const auto& [size, theme, state, wall_time] = request;
  if (size.width < 1 || size.height < 1 ||
      static_cast<long long>(size.width) * static_cast<long long>(size.height) >
          32'000'000)
  {
    return ryx::err(std::make_error_code(std::errc::invalid_argument));
  }
  static const bool fonts_ready = FcInit() != 0;
  if (!fonts_ready) {
    return ryx::err(std::make_error_code(std::errc::no_such_device));
  }
  if (!_impl->canvas) {
    _impl->canvas.emplace();
  }
  auto& canvas = *_impl->canvas;
  canvas.begin();
  auto frame = ui::make_frame(size);
  std::vector<Hit> hits;
  const ui::Drawing drawing{.canvas = canvas,
                            .frame = frame,
                            .theme = theme,
                            .state = state,
                            .hits = hits};
  switch (state.mode) {
    case Mode::clock:
      ui::draw_clock(drawing, wall_time);
      break;
    case Mode::timer:
      ui::draw_timer(drawing, wall_time);
      break;
    case Mode::stopwatch:
      ui::draw_stopwatch(drawing);
      break;
  }
  _draw_nav(drawing);
  auto placements = canvas.finish();
  if (placements) {
    _impl->hits = std::move(hits);
  }
  return placements;
}

std::optional<Command> Renderer::click(int x, int y) const
{
  const auto it = std::find_if(
      _impl->hits.rbegin(), _impl->hits.rend(), [x, y](const Hit& hit) {
        return hit.click.has_value() && hit.region.contains(x, y);
      });
  return it != _impl->hits.rend() ? it->click : std::nullopt;
}

std::optional<Command> Renderer::scroll(const Event& event) const
{
  if (event.value == 0) {
    return std::nullopt;
  }
  const auto it = std::find_if(
      _impl->hits.rbegin(), _impl->hits.rend(), [&event](const Hit& hit) {
        return hit.scroll.has_value() && hit.region.contains(event.x, event.y);
      });
  if (it == _impl->hits.rend()) {
    return std::nullopt;
  }
  return it->scroll.transform([&event](const ui::ScrollTarget& target) -> Command {
    if (const auto* unit = std::get_if<Unit>(&target)) {
      return StepUnit{.direction = event.value, .unit = *unit};
    }
    return ScrollLaps{.direction = event.value};
  });
}

}
