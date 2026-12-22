#include "model/command.hpp"
#include "model/snapshot.hpp"
#include "ui/canvas.hpp"
#include "ui/drawing.hpp"
#include "ui/text.hpp"

#include <array>
#include <chrono>
#include <cstddef>
#include <ctime>
#include <string>
#include <string_view>

namespace clock_app::ui {
namespace {

struct PresetLabel
{
  std::string_view text;
  int seconds;
};

constexpr std::array<PresetLabel, 5> PRESETS{
    {{.text = "5m", .seconds = 300},
     {.text = "15m", .seconds = 900},
     {.text = "25m", .seconds = 1500},
     {.text = "30m", .seconds = 1800},
     {.text = "1h", .seconds = 3600}}
};

void _draw_presets(const Drawing& drawing, double baseline)
{
  auto& canvas = drawing.canvas.get();
  const auto& frame = drawing.frame;
  const auto& theme = drawing.theme;
  const auto& state = drawing.state;
  auto& hits = drawing.hits.get();
  const auto scale = frame.scale;
  const auto step = 52.0 * scale;
  const auto first = (frame.width / 2.0) - (step * 2.0);
  for (std::size_t i = 0; i < PRESETS.size(); ++i) {
    const auto& preset = PRESETS.at(i);
    const auto x = first + (static_cast<double>(i) * step);
    const auto selected =
        std::chrono::duration_cast<std::chrono::seconds>(state.duration.total())
            .count() == preset.seconds;
    const auto style = TextStyle{.size = 12.0 * scale,
                                 .color = selected ? theme.accent : theme.muted,
                                 .opacity = selected ? 1.0 : 0.8,
                                 .spacing = 0.0,
                                 .weight = selected ? 500 : 400};
    canvas.text(
        preset.text,
        {.x = x, .baseline = baseline, .style = style, .align = Align::center});
    hits.push_back(Hit{
        .region = {.x = x - (step / 2.0),
                   .y = baseline - (17.0 * scale),
                   .width = step,
                   .height = 25.0 * scale},
        .click = Preset{.seconds = preset.seconds}
    });
  }
}

struct Wheel
{
  int index;
  double x;
  double y;
};

void _wheel_hits(const Drawing& drawing, const Wheel& wheel)
{
  const auto scale = drawing.frame.scale;
  const auto& [index, x, y] = wheel;
  auto& hits = drawing.hits.get();
  const auto left = x - (47.0 * scale);
  const auto width = 94.0 * scale;
  const auto unit = static_cast<Unit>(index);
  hits.push_back(Hit{
      .region = {.x = left,
                 .y = y + (13.0 * scale),
                 .width = width,
                 .height = 153.0 * scale},
      .click = unit,
      .scroll = unit
  });
  hits.push_back(Hit{
      .region = {.x = left,
                 .y = y + (38.0 * scale),
                 .width = width,
                 .height = 27.0 * scale},
      .click = StepUnit{.direction = -1, .unit = unit},
      .scroll = unit
  });
  hits.push_back(Hit{
      .region = {.x = left,
                 .y = y + (130.0 * scale),
                 .width = width,
                 .height = 36.0 * scale},
      .click = StepUnit{.direction = 1, .unit = unit},
      .scroll = unit
  });
}

void _draw_wheel(const Drawing& drawing, const Wheel& wheel)
{
  auto& canvas = drawing.canvas.get();
  const auto& frame = drawing.frame;
  const auto& theme = drawing.theme;
  const auto& state = drawing.state;
  const auto& [index, x, y] = wheel;
  const auto scale = frame.scale;
  constexpr std::array<std::string_view, 3> labels{"HOURS", "MINUTES", "SECONDS"};
  const std::array<int, 3> values{state.duration.hours, state.duration.minutes,
                                  state.duration.seconds};
  const auto i = static_cast<std::size_t>(index);
  const auto value = values.at(i);
  const auto capacity = index == 0 ? 24 : 60;
  const bool active = static_cast<int>(state.unit) == index;
  const auto color = active ? theme.accent : theme.foreground;
  const auto title = TextStyle{.size = 10.0 * scale,
                               .color = active ? theme.accent : theme.muted,
                               .opacity = active ? 1.0 : 0.6,
                               .spacing = 0.16,
                               .weight = 500};
  const auto adjacent = digits({.size = 22.0 * scale,
                                .color = theme.muted,
                                .opacity = 0.31,
                                .spacing = -0.04});
  const auto current = digits({.size = 65.0 * scale, .color = color});
  canvas.text(labels.at(i), {.x = x,
                             .baseline = y + (31.0 * scale),
                             .style = title,
                             .align = Align::center});
  canvas.text(padded((value + capacity - 1) % capacity),
              {.x = x,
               .baseline = y + (60.0 * scale),
               .style = adjacent,
               .align = Align::center});
  canvas.text(padded(value), {.x = x,
                              .baseline = y + (122.0 * scale),
                              .style = current,
                              .align = Align::center});
  canvas.text(padded((value + 1) % capacity), {.x = x,
                                               .baseline = y + (153.0 * scale),
                                               .style = adjacent,
                                               .align = Align::center});

  _wheel_hits(drawing, wheel);
}

void _draw_picker(const Drawing& drawing)
{
  auto& canvas = drawing.canvas.get();
  const auto& frame = drawing.frame;
  const auto& theme = drawing.theme;
  const auto scale = frame.scale;
  const auto center = frame.width / 2.0;
  const auto y = frame.body.y + ((frame.body.height - 197.0 * scale) / 2.0);
  canvas.text("SET TIMER", {
                               .x = center,
                               .baseline = y + (7.0 * scale),
                               .style = TextStyle{.size = 12.0 * scale,
                                                  .color = theme.muted,
                                                  .opacity = 0.95,
                                                  .spacing = 0.22,
                                                  .weight = 500},
                               .align = Align::center
  });
  const auto offset = 118.0 * scale;
  for (int i = 0; i < 3; ++i) {
    _draw_wheel(
        drawing,
        {.index = i, .x = center + (offset * static_cast<double>(i - 1)), .y = y});
  }
  const auto separator =
      digits({.size = 40.0 * scale, .color = theme.muted, .opacity = 0.65});
  canvas.text(":", {.x = center - (offset / 2.0),
                    .baseline = y + (119.0 * scale),
                    .style = separator,
                    .align = Align::center});
  canvas.text(":", {.x = center + (offset / 2.0),
                    .baseline = y + (119.0 * scale),
                    .style = separator,
                    .align = Align::center});
  _draw_presets(drawing, y + (188.0 * scale));
}

[[nodiscard]] std::string _title(Milliseconds duration)
{
  using namespace std::chrono;
  const auto seconds = duration_cast<std::chrono::seconds>(duration).count();
  if (seconds > 0 && seconds % 3600 == 0) {
    return std::to_string(seconds / 3600) + " HOUR TIMER";
  }
  if (seconds > 0 && seconds % 60 == 0) {
    return std::to_string(seconds / 60) + " MINUTE TIMER";
  }
  return "COUNTDOWN";
}

}

void draw_timer(const Drawing& drawing, std::time_t time)
{
  const auto& frame = drawing.frame;
  const auto& state = drawing.state;
  if (state.timer_phase == TimerPhase::ready) {
    _draw_picker(drawing);
    return;
  }
  const auto heading = state.timer_phase == TimerPhase::finished
                           ? std::string{"TIMER COMPLETE"}
                           : _title(state.timer_initial);
  auto remaining = duration_text(state.remaining, true);
  std::string detail;
  switch (state.timer_phase) {
    case TimerPhase::ready:
      break;
    case TimerPhase::paused:
      detail = "Paused";
      break;
    case TimerPhase::finished:
      detail = "Time is up";
      break;
    case TimerPhase::running:
    {
      const auto seconds =
          std::chrono::ceil<std::chrono::seconds>(state.remaining).count();
      detail = "Ends at " +
               wall_text(time + static_cast<std::time_t>(seconds), "%H:%M");
      break;
    }
  }
  const auto fraction = state.timer_initial.count() > 0
                            ? static_cast<double>(state.remaining.count()) /
                                  static_cast<double>(state.timer_initial.count())
                            : 0.0;
  draw_face(drawing, {.heading = heading,
                      .main = remaining,
                      .minor = "",
                      .detail = detail,
                      .region = frame.body,
                      .digit_size = 108.0 * frame.scale,
                      .progress = fraction});
}

}
