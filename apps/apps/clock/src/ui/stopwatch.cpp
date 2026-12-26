#include "model/command.hpp"
#include "model/snapshot.hpp"
#include "theme/theme.hpp"
#include "ui/canvas.hpp"
#include "ui/drawing.hpp"
#include "ui/text.hpp"

#include <algorithm>
#include <cmath>
#include <cstddef>

namespace clock_app::ui {
namespace {
struct LapTable
{
  Rect area;
  std::size_t count{};
};

struct LapGrid
{
  Rect area;
  double left{};
  double split{};
  double right{};
};

void _lap_heading(const Drawing& drawing, const LapGrid& grid)
{
  auto& canvas = drawing.canvas.get();
  const auto& theme = drawing.theme;
  const auto scale = drawing.frame.scale;
  const auto& [area, left, split, right] = grid;
  const auto heading = TextStyle{.size = 9.0 * scale,
                                 .color = theme.muted,
                                 .opacity = 0.75,
                                 .spacing = 0.16,
                                 .weight = 500};
  const double header = area.y + (14.0 * scale);
  canvas.line({
      .from = {.x = left,  .y = area.y + (0.6 * scale)},
      .to = {.x = right, .y = area.y + (0.6 * scale)},
      .thickness = scale * 0.7,
      .color = theme.muted,
      .opacity = 0.25
  });
  canvas.text("LAP", {.x = left, .baseline = header, .style = heading});
  canvas.text(
      "SPLIT",
      {.x = split, .baseline = header, .style = heading, .align = Align::right});
  canvas.text(
      "TOTAL",
      {.x = right, .baseline = header, .style = heading, .align = Align::right});
}

struct LapRow
{
  LapGrid grid;
  Lap lap;
  Color color;
  double baseline{};
  std::size_t number{};
  std::size_t offset{};
  bool first{};
};

void _draw_lap_row(const Drawing& drawing, const LapRow& row)
{
  auto& canvas = drawing.canvas.get();
  const auto scale = drawing.frame.scale;
  const auto& theme = drawing.theme;
  const auto& lap = row.lap;
  const auto& grid = row.grid;
  const auto text =
      digits({.size = 13.0 * scale, .color = row.color, .spacing = 0.0});
  const auto secondary = digits({.size = 13.0 * scale,
                                 .color = theme.muted,
                                 .opacity = 0.85,
                                 .spacing = 0.0});
  const auto number = digits({.size = 13.0 * scale,
                              .color = row.first ? theme.accent : theme.muted,
                              .opacity = row.first ? 1.0 : 0.85,
                              .spacing = 0.0});
  canvas.text(padded(static_cast<long long>(row.number)),
              {.x = grid.left, .baseline = row.baseline, .style = number});
  canvas.text(duration_text(lap.split) + centiseconds(lap.split),
              {.x = grid.split,
               .baseline = row.baseline,
               .style = text,
               .align = Align::right});
  canvas.text(duration_text(lap.total) + centiseconds(lap.total),
              {.x = grid.right,
               .baseline = row.baseline,
               .style = secondary,
               .align = Align::right});
  drawing.hits.get().push_back({
      .region = {.x = grid.left,
                 .y = row.baseline - (15.0 * scale),
                 .width = grid.right - grid.left,
                 .height = 18.0 * scale},
      .click = SelectLap{.offset = row.offset}
  });
}

struct SplitRange
{
  Milliseconds split;
  Milliseconds fastest;
  Milliseconds slowest;
  Color ordinary;
};

Color _split_color(const Theme& theme, const SplitRange& range)
{
  if (range.fastest == range.slowest) {
    return range.ordinary;
  }
  if (range.split == range.fastest) {
    return theme.success;
  }
  return range.split == range.slowest ? theme.error : range.ordinary;
}

void _draw_laps(const Drawing& drawing, const LapTable& table)
{
  const auto& state = drawing.state;
  const auto& theme = drawing.theme;
  const auto& [area, count] = table;
  if (state.laps.empty()) {
    return;
  }
  const double scale = drawing.frame.scale;
  const double width = std::min(area.width - (18.0 * scale), 365.0 * scale);
  const double left = area.x + ((area.width - width) / 2.0);
  const LapGrid grid{.area = area,
                     .left = left,
                     .split = left + (width * 0.57),
                     .right = left + width};
  _lap_heading(drawing, grid);
  const double header = area.y + (14.0 * scale);
  const auto [fastest, slowest] = std::ranges::minmax(state.laps, {}, &Lap::split);
  const auto offset = std::min(state.lap_scroll, state.laps.size() - 1);
  for (std::size_t row = 0; row < count; ++row) {
    const auto visible = offset + row;
    const auto index = state.laps.size() - 1 - visible;
    const auto& lap = state.laps[index];
    const auto ordinary = visible == 0 ? theme.foreground : theme.muted;
    const auto color = _split_color(theme, {.split = lap.split,
                                            .fastest = fastest.split,
                                            .slowest = slowest.split,
                                            .ordinary = ordinary});
    _draw_lap_row(
        drawing,
        {.grid = grid,
         .lap = lap,
         .color = color,
         .baseline = header + ((static_cast<double>(row) + 1.0) * 18.0 * scale),
         .number = index + 1U,
         .offset = visible,
         .first = row == 0});
  }
  drawing.hits.get().push_back(Hit{.region = area, .scroll = LapList{}});
}

}

void draw_stopwatch(const Drawing& drawing)
{
  const auto& frame = drawing.frame;
  const auto& state = drawing.state;
  const auto time = duration_text(state.elapsed);
  const auto minor = centiseconds(state.elapsed);
  auto face = frame.body;
  auto size = 108.0 * frame.scale;
  if (!state.laps.empty()) {
    const auto offset = std::min(state.lap_scroll, state.laps.size() - 1);
    const auto max_rows = static_cast<std::size_t>(std::clamp(
        std::floor(frame.body.height * 0.37 / (18.0 * frame.scale)) - 1.0, 1.0,
        6.0));
    const auto rows = std::min(max_rows, state.laps.size() - offset);
    const auto table_height =
        (18.0 + (18.0 * static_cast<double>(rows))) * frame.scale;
    face.height -= table_height + (8.0 * frame.scale);
    size = 82.0 * frame.scale;
    Rect area{.x = frame.body.x,
              .y = frame.body.y + face.height + (8.0 * frame.scale),
              .width = frame.body.width,
              .height = table_height};
    _draw_laps(drawing, {.area = area, .count = rows});
  }
  draw_face(drawing, {.heading = "STOPWATCH",
                      .main = time,
                      .minor = minor,
                      .detail = state.stopwatch_running ||
                                        state.elapsed == Milliseconds::zero()
                                    ? ""
                                    : "Paused",
                      .region = face,
                      .digit_size = size});
}

}
