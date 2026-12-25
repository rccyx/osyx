#include "ui/drawing.hpp"
#include "ui/text.hpp"

#include <algorithm>

namespace clock_app::ui {
namespace {
struct FaceMetrics
{
  TextStyle main_style;
  TextStyle minor_style;
  Metrics main;
  Metrics minor;
  double width{};
  double height{};
  double baseline{};
  double gap{};
};

[[nodiscard]] FaceMetrics _measure_face(const Drawing& drawing,
                                        const FaceLayout& face)
{
  auto& canvas = drawing.canvas.get();
  const auto& theme = drawing.theme;
  const auto size = face.digit_size;
  FaceMetrics metrics{};
  metrics.main_style = digits({.size = size, .color = theme.foreground});
  metrics.minor_style = digits({.size = size * 0.34,
                                .color = theme.accent,
                                .opacity = 1.0,
                                .spacing = -0.035});
  metrics.main = canvas.measure(face.main, metrics.main_style);
  if (!face.minor.empty()) {
    metrics.gap = size * 0.11;
    metrics.minor = canvas.measure(face.minor, metrics.minor_style);
  }
  metrics.width = metrics.main.width + metrics.gap + metrics.minor.width;
  metrics.baseline = std::max(metrics.main.baseline, metrics.minor.baseline);
  metrics.height =
      metrics.baseline + std::max(metrics.main.height - metrics.main.baseline,
                                  metrics.minor.height - metrics.minor.baseline);
  return metrics;
}

FaceMetrics _fit_digits(const Drawing& drawing, FaceLayout fitted)
{
  auto measured = _measure_face(drawing, fitted);
  const auto available_width = fitted.region.width;
  const auto available_height = fitted.region.height;
  for (int attempt = 0; attempt < 3; ++attempt) {
    const auto ratio =
        std::min({1.0, available_width / std::max(measured.width, 1.0),
                  available_height / std::max(measured.height, 1.0)});
    if (ratio >= 1.0) {
      break;
    }
    fitted.digit_size = std::max(1.0, fitted.digit_size * ratio * 0.99);
    measured = _measure_face(drawing, fitted);
  }
  return measured;
}

struct Progress
{
  Rect region;
  double y{};
  double fraction{};
};

void _draw_progress(const Drawing& drawing, const Progress& progress)
{
  const auto scale = drawing.frame.scale;
  auto& canvas = drawing.canvas.get();
  const auto color = drawing.theme.accent;
  const auto width = std::min(progress.region.width * 0.7, 310.0 * scale);
  const auto start = progress.region.x + ((progress.region.width - width) / 2.0);
  const auto y = progress.y;
  canvas.line({
      .from = {.x = start,         .y = y},
      .to = {.x = start + width, .y = y},
      .thickness = 3.0 * scale,
      .color = color,
      .opacity = 0.17
  });
  const auto fraction = std::clamp(progress.fraction, 0.0, 1.0);
  if (fraction > 0.0) {
    canvas.line({
        .from = {.x = start,                      .y = y},
        .to = {.x = start + (width * fraction), .y = y},
        .thickness = 3.0 * scale,
        .color = color
    });
  }
}

struct CaptionStyle
{
  std::string_view text;
  TextFit fit;
  double gap{};
};

class Caption final
{
private:
  std::string_view _text;
  double _gap;
  TextStyle _style;
  Metrics _metrics;

public:
  Caption(const Canvas& canvas, const CaptionStyle& caption)
      : _text(caption.text)
      , _gap(_text.empty() ? 0.0 : caption.gap)
      , _style(_text.empty() ? caption.fit.style : canvas.fit(_text, caption.fit))
      , _metrics(_text.empty() ? Metrics{} : canvas.measure(_text, _style))
  {
  }

  [[nodiscard]] double height() const
  {
    return _metrics.height + _gap;
  }

  [[nodiscard]] double gap() const
  {
    return _gap;
  }

  void draw(Canvas& canvas, Point origin) const
  {
    if (!_text.empty()) {
      canvas.text(_text, {.x = origin.x,
                          .baseline = origin.y + _metrics.baseline,
                          .style = _style,
                          .align = Align::center});
    }
  }
};

}

void draw_face(const Drawing& drawing, const FaceLayout& face)
{
  auto& canvas = drawing.canvas.get();
  const auto& frame = drawing.frame;
  const auto& theme = drawing.theme;
  const auto& region = face.region;
  const auto scale = frame.scale;
  const double center = region.x + (region.width / 2.0);
  const Caption heading(canvas, {
                                    .text = face.heading,
                                    .fit = {.style = {.size = 12.0 * scale,
                                                      .color = theme.muted,
                                                      .opacity = 0.94,
                                                      .spacing = 0.22,
                                                      .weight = 500},
                                            .width = region.width},
                                    .gap = 15.0 * scale
  });
  const Caption detail(canvas, {
                                   .text = face.detail,
                                   .fit = {.style = {.size = 13.0 * scale,
                                                     .color = theme.muted,
                                                     .opacity = 0.9,
                                                     .spacing = 0.10},
                                           .width = region.width},
                                   .gap = 13.0 * scale
  });
  const auto progress_gap = face.progress ? 16.0 * scale : 0.0;
  const auto fixed_height = heading.height() + detail.height() + progress_gap;
  auto fitted = face;
  fitted.region.width = std::max(1.0, region.width - (6.0 * scale));
  fitted.region.height = std::max(1.0, region.height - fixed_height);
  const auto measured = _fit_digits(drawing, fitted);
  const auto total = fixed_height + measured.height;
  auto y = region.y + ((region.height - total) / 2.0);
  heading.draw(canvas, {.x = center, .y = y});
  y += heading.height();
  const auto left = center - (measured.width / 2.0);
  const auto baseline = y + measured.baseline;
  canvas.text(face.main,
              {.x = left, .baseline = baseline, .style = measured.main_style});
  if (!face.minor.empty()) {
    canvas.text(face.minor, {.x = left + measured.main.width + measured.gap,
                             .baseline = baseline,
                             .style = measured.minor_style});
  }
  y += measured.height;
  if (const auto progress = face.progress) {
    _draw_progress(
        drawing,
        {.region = region, .y = y + (progress_gap * 0.65), .fraction = *progress});
    y += progress_gap;
  }
  detail.draw(canvas, {.x = center, .y = y + detail.gap()});
}

}
