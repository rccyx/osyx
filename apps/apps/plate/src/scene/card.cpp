#include "scene/card.hpp"

#include "machine/machine.hpp"
#include "theme/theme.hpp"

#include <algorithm>
#include <array>
#include <cairo.h>
#include <cstddef>
#include <format>
#include <memory>
#include <numbers>
#include <pango/pangocairo.h>
#include <string>
#include <string_view>
#include <vector>

namespace plate {
namespace {
constexpr const char* FONTS = "Plus Jakarta Sans, Inter, sans-serif";

struct Style
{
  double size{};
  Color color;
  int weight{500};
  double spacing{};
  double anchor{};
};

struct Spot
{
  double x{}, y{};
};

struct Gauge
{
  std::string_view name;
  std::string_view note;
  Usage usage;
  std::string size;
};

class Painter final
{
private:
  std::unique_ptr<cairo_surface_t, decltype(&cairo_surface_destroy)> _surface;
  std::unique_ptr<cairo_t, decltype(&cairo_destroy)> _context;

  [[nodiscard]] PangoLayout* _shape(std::string_view text, const Style& style)
  {
    auto* layout = pango_cairo_create_layout(_context.get());
    pango_context_set_round_glyph_positions(pango_layout_get_context(layout), 0);
    auto* font = pango_font_description_from_string(FONTS);
    pango_font_description_set_weight(font,
                                      static_cast<PangoWeight>(style.weight));
    pango_font_description_set_absolute_size(font, style.size * PANGO_SCALE);
    pango_layout_set_font_description(layout, font);
    pango_font_description_free(font);
    auto* attributes = pango_attr_list_new();
    pango_attr_list_insert(attributes,
                           pango_attr_letter_spacing_new(static_cast<int>(
                               style.spacing * style.size * PANGO_SCALE)));
    pango_layout_set_attributes(layout, attributes);
    pango_attr_list_unref(attributes);
    pango_layout_set_text(layout, text.data(), static_cast<int>(text.size()));
    return layout;
  }

  void _color(const Color& color, double opacity)
  {
    const auto [red, green, blue] = color;
    cairo_set_source_rgba(_context.get(), static_cast<double>(red),
                          static_cast<double>(green), static_cast<double>(blue),
                          opacity);
  }

public:
  Painter(int width, int height)
      : _surface(cairo_image_surface_create(CAIRO_FORMAT_ARGB32, width, height),
                 cairo_surface_destroy)
      , _context(cairo_create(_surface.get()), cairo_destroy)
  {
    auto* options = cairo_font_options_create();
    cairo_font_options_set_antialias(options, CAIRO_ANTIALIAS_GRAY);
    cairo_font_options_set_hint_style(options, CAIRO_HINT_STYLE_NONE);
    cairo_font_options_set_hint_metrics(options, CAIRO_HINT_METRICS_OFF);
    cairo_set_font_options(_context.get(), options);
    cairo_font_options_destroy(options);
  }

  void scale(double factor)
  {
    cairo_scale(_context.get(), factor, factor);
  }

  void move_down(double distance)
  {
    cairo_translate(_context.get(), 0.0, distance);
  }

  double text(std::string_view text, Spot spot, const Style& style)
  {
    auto* layout = _shape(text, style);
    PangoRectangle extents{};
    pango_layout_get_extents(layout, nullptr, &extents);
    const auto width = static_cast<double>(extents.width) / PANGO_SCALE;
    const auto baseline =
        static_cast<double>(pango_layout_get_baseline(layout)) / PANGO_SCALE;
    _color(style.color, 1.0);
    cairo_move_to(_context.get(), spot.x - (style.anchor * width),
                  spot.y - baseline);
    pango_cairo_show_layout(_context.get(), layout);
    g_object_unref(layout);
    return width;
  }

  double measure(std::string_view text, const Style& style)
  {
    auto* layout = _shape(text, style);
    PangoRectangle extents{};
    pango_layout_get_extents(layout, nullptr, &extents);
    g_object_unref(layout);
    return static_cast<double>(extents.width) / PANGO_SCALE;
  }

  void line(Spot from, double width, const Color& color, double opacity)
  {
    cairo_set_line_cap(_context.get(), CAIRO_LINE_CAP_ROUND);
    cairo_set_line_width(_context.get(), 5.0);
    _color(color, opacity);
    cairo_move_to(_context.get(), from.x + 2.5, from.y);
    cairo_line_to(_context.get(), from.x + std::max(width - 2.5, 2.6), from.y);
    cairo_stroke(_context.get());
  }

  void dot(Spot center, double radius, const Color& color)
  {
    _color(color, 1.0);
    cairo_arc(_context.get(), center.x, center.y, radius, 0.0,
              2.0 * std::numbers::pi);
    cairo_fill(_context.get());
  }

  [[nodiscard]] std::vector<unsigned char> pixels()
  {
    cairo_surface_flush(_surface.get());
    const auto* const data = cairo_image_surface_get_data(_surface.get());
    if (data == nullptr) {
      return {};
    }
    const auto rows =
        static_cast<std::size_t>(cairo_image_surface_get_height(_surface.get()));
    const auto stride =
        static_cast<std::size_t>(cairo_image_surface_get_stride(_surface.get()));
    return {data, data + (rows * stride)};
  }
};

std::string _capacity(double gigabytes, double terabyte)
{
  return gigabytes < terabyte ? std::format("{:.0f} GB", gigabytes)
                              : std::format("{:.3g} TB", gigabytes / terabyte);
}

void _flavor(Painter& painter, const Theme& theme, double right)
{
  constexpr double dots = 24.0 + (4.0 * 28.0);
  const auto name = display_name(theme.name);
  Style style{.size = 25, .color = theme.accent, .weight = 700, .spacing = 0.10};
  const auto wanted = painter.measure(name, style);
  style.size *= std::min(1.0, (right - dots) / wanted);
  auto x = painter.text(name, {.x = 0, .y = 180}, style) + 24.0;
  const std::array palette{theme.shade, theme.body, theme.accent,
                           theme.foreground};
  for (const auto& color : palette) {
    painter.dot({.x = x + 10.0, .y = 171}, 10.0, color);
    x += 28.0;
  }
}

void _gauge(Painter& painter, const Card& card, const Gauge& gauge)
{
  const auto& theme = card.theme;
  const auto right = card.layout.card.width / card.layout.scale;
  const auto [used, total] = gauge.usage;
  const auto filled =
      std::min(1.0, static_cast<double>(used) / static_cast<double>(total));
  const auto width =
      painter.text(gauge.name, {}, {.size = 20, .color = theme.muted});
  painter.text(gauge.note, {.x = width + 10.0},
               {.size = 18, .color = theme.muted});
  painter.text(
      gauge.size, {.x = right},
      {.size = 20, .color = theme.foreground, .weight = 600, .anchor = 1.0});
  painter.line({.y = 17}, right, theme.body, 0.28);
  painter.line({.y = 17}, right * filled, theme.accent, 1.0);
}

void _gauges(Painter& painter, const Card& card)
{
  const auto& machine = card.machine;
  const std::array gauges{
      Gauge{.name = machine.graphics.name,
            .note = "graphics",
            .usage = machine.graphics.usage,
            .size = machine.graphics.size},
      Gauge{.name = machine.memory_type,
            .note = "",
            .usage = machine.memory,
            .size = _capacity(static_cast<double>(machine.memory.total), 1024)},
      Gauge{.name = machine.drive,
            .note = "",
            .usage = machine.storage,
            .size = _capacity(static_cast<double>(machine.storage.total), 1000)}
  };
  painter.move_down(430);
  for (const auto& gauge : gauges) {
    if (gauge.usage.total > 0) {
      _gauge(painter, card, gauge);
      painter.move_down(66);
    }
  }
}

void _processor(Painter& painter, const Card& card, double right)
{
  constexpr double smallest = 0.8;
  const auto& theme = card.theme;
  const auto& [name, generation] = card.machine.processor;
  const auto cores = painter.text(
      card.machine.cores, {.x = right, .y = 272},
      {.size = 20, .color = theme.accent, .weight = 600, .anchor = 1.0});
  const auto room = right - cores - 24.0;
  Style bold{.size = 30,
             .color = theme.foreground,
             .weight = 600,
             .spacing = -0.01};
  Style quiet{.size = 20, .color = theme.muted};
  const auto wanted = painter.measure(name, bold);
  const auto both = wanted + 14.0 + painter.measure(generation, quiet);
  const auto fits = room / both >= smallest;
  const auto scale = std::min(1.0, room / (fits ? both : wanted));
  bold.size *= scale;
  quiet.size *= scale;
  const auto width = painter.text(name, {.x = 0, .y = 272}, bold);
  if (fits) {
    painter.text(generation, {.x = width + (14.0 * scale), .y = 272}, quiet);
  }
}
}

std::vector<unsigned char> draw_card(const Card& card)
{
  const auto& [machine, theme, layout] = card;
  Painter painter(layout.card.width, layout.card.height);
  painter.scale(layout.scale);
  const auto right = layout.card.width / layout.scale;
  painter.text(
      machine.system, {.x = -3, .y = 56},
      {.size = 72, .color = theme.foreground, .weight = 700, .spacing = -0.035});
  const auto width = painter.text(
      machine.codename, {.x = 0, .y = 101},
      {.size = 32, .color = theme.muted, .weight = 300, .spacing = -0.01});
  if (!machine.version.empty()) {
    painter.text(std::format("(v{})", machine.version),
                 {.x = width + 11.0, .y = 101},
                 {.size = 21, .color = theme.muted, .weight = 400});
  }
  _flavor(painter, theme, right);
  _processor(painter, card, right);
  _gauges(painter, card);
  return painter.pixels();
}
}
