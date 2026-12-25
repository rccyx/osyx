#include "ui/canvas.hpp"

#include "ui/cairo.hpp"

#include <algorithm>
#include <array>
#include <cmath>
#include <limits>
#include <map>
#include <string>
#include <utility>
#include <variant>

namespace clock_app::ui {
namespace {

constexpr double SCALE = PANGO_SCALE;
constexpr std::uint64_t TEXTURE_LIFETIME = 96;

using Surface = std::unique_ptr<cairo_surface_t, decltype(&cairo_surface_destroy)>;
using Context = std::unique_ptr<cairo_t, decltype(&cairo_destroy)>;
using Layout = std::unique_ptr<PangoLayout, decltype(&g_object_unref)>;
using Font = std::unique_ptr<PangoFont, decltype(&g_object_unref)>;
using Ink = std::array<double, 4>;

struct Bounds
{
  int left{}, top{}, width{}, height{};
};

struct GlyphImage
{
  std::uintptr_t font{};
  PangoGlyph glyph{};
  Ink ink{};
  auto operator<=>(const GlyphImage&) const = default;
};

struct LineImage
{
  std::array<double, 5> geometry;
  Ink ink;
  auto operator<=>(const LineImage&) const = default;
};

using ImageKey = std::variant<GlyphImage, LineImage>;

struct Pen
{
  double x{};
  double baseline{};
  Ink ink{};
};

struct Glyph
{
  PangoFont* font;
  PangoGlyphInfo shape;
};

struct CachedImage
{
  Texture texture;
  Font font{nullptr, g_object_unref};
  std::uint64_t last_used{};
};

[[nodiscard]] Context _context(int width, int height)
{
  const Surface surface(
      cairo_image_surface_create(CAIRO_FORMAT_ARGB32, width, height),
      cairo_surface_destroy);
  Context context(cairo_create(surface.get()), cairo_destroy);
  cairo_set_antialias(context.get(), CAIRO_ANTIALIAS_BEST);
  auto* options = cairo_font_options_create();
  cairo_font_options_set_antialias(options, CAIRO_ANTIALIAS_GRAY);
  cairo_set_font_options(context.get(), options);
  cairo_font_options_destroy(options);
  return context;
}

[[nodiscard]] Ink _ink(Color color, double opacity)
{
  return {color.r, color.g, color.b, opacity};
}

void _source(cairo_t* context, const Ink& ink)
{
  const auto [red, green, blue, alpha] = ink;
  cairo_set_source_rgba(context, red, green, blue, alpha);
}

[[nodiscard]] Metrics _metrics(PangoLayout* layout)
{
  PangoRectangle logical{};
  pango_layout_get_extents(layout, nullptr, &logical);
  return {.width = static_cast<double>(logical.width) / SCALE,
          .height = static_cast<double>(logical.height) / SCALE,
          .baseline =
              static_cast<double>(pango_layout_get_baseline(layout)) / SCALE};
}

}

bool Rect::contains(int px, int py) const
{
  const auto xpixel = static_cast<double>(px);
  const auto ypixel = static_cast<double>(py);
  return xpixel >= x && ypixel >= y && xpixel < x + width && ypixel < y + height;
}

struct Canvas::Impl final
{
  Context layout_context = _context(1, 1);
  std::unique_ptr<PangoContext, decltype(&g_object_unref)> pango{
      pango_cairo_create_context(layout_context.get()), g_object_unref};
  std::map<ImageKey, CachedImage> images;
  std::vector<Placement> placements;
  std::uint64_t frame{};
  std::uint64_t next_id{};
  cairo_status_t status{};

  template <class Draw>
  CachedImage& image(const ImageKey& key, const Bounds& bounds, Draw draw)
  {
    auto [entry, inserted] = images.try_emplace(key);
    auto& asset = entry->second;
    asset.last_used = frame;
    if (inserted) {
      auto context = _context(bounds.width, bounds.height);
      draw(context.get(), asset);
      asset.texture = {.id = ++next_id,
                       .width = bounds.width,
                       .height = bounds.height,
                       .png = {}};
      const auto write = [](void* data, const unsigned char* bytes,
                            unsigned int length) {
        auto& png = *static_cast<std::vector<unsigned char>*>(data);
        png.insert(png.end(), bytes, bytes + length);
        return CAIRO_STATUS_SUCCESS;
      };
      auto result = cairo_status(context.get());
      if (result == CAIRO_STATUS_SUCCESS) {
        result = cairo_surface_write_to_png_stream(cairo_get_target(context.get()),
                                                   write, &asset.texture.png);
      }
      if (result != CAIRO_STATUS_SUCCESS) {
        status = result;
        images.erase(entry);
        return failed;
      }
    }
    return asset;
  }

  void draw(const PangoGlyphItem& run, Pen pen)
  {
    for (int i = 0; i < run.glyphs->num_glyphs; ++i) {
      const auto& shape = run.glyphs->glyphs[i];
      draw({.font = run.item->analysis.font, .shape = shape}, pen);
      pen.x += shape.geometry.width / SCALE;
    }
  }

  void draw(const Glyph& glyph, const Pen& pen)
  {
    PangoRectangle extents{};
    pango_font_get_glyph_extents(glyph.font, glyph.shape.glyph, &extents, nullptr);
    if (extents.width <= 0 || extents.height <= 0) {
      return;
    }
    pango_extents_to_pixels(&extents, nullptr);
    const Bounds bounds{.left = extents.x - 1,
                        .top = extents.y - 1,
                        .width = extents.width + 2,
                        .height = extents.height + 2};
    const GlyphImage key{.font = reinterpret_cast<std::uintptr_t>(glyph.font),
                         .glyph = glyph.shape.glyph,
                         .ink = pen.ink};
    const auto& asset =
        image(key, bounds, [&](cairo_t* context, CachedImage& cached) {
          cached.font.reset(static_cast<PangoFont*>(g_object_ref(glyph.font)));
          auto single = glyph.shape;
          single.geometry = {};
          PangoGlyphString string{.num_glyphs = 1,
                                  .glyphs = &single,
                                  .log_clusters = nullptr,
                                  .space = 0};
          _source(context, pen.ink);
          cairo_move_to(context, -bounds.left, -bounds.top);
          pango_cairo_show_glyph_string(context, glyph.font, &string);
        });
    const auto& offset = glyph.shape.geometry;
    placements.push_back(
        {.texture = asset.texture,
         .x = static_cast<int>(std::lround(pen.x + (offset.x_offset / SCALE))) +
              bounds.left,
         .y = static_cast<int>(
                  std::lround(pen.baseline + (offset.y_offset / SCALE))) +
              bounds.top});
  }

  CachedImage failed;
};

Canvas::Canvas()
    : _impl(std::make_unique<Impl>())
{
}

Canvas::~Canvas() = default;

void Canvas::begin()
{
  _impl->placements.clear();
  _impl->status = cairo_status(_impl->layout_context.get());
  ++_impl->frame;
  std::erase_if(_impl->images, [this](const auto& entry) {
    return _impl->frame - entry.second.last_used > TEXTURE_LIFETIME;
  });
}

PangoLayout* Canvas::_layout(std::string_view text, const TextStyle& style) const
{
  auto* layout = pango_layout_new(_impl->pango.get());
  auto* font = pango_font_description_new();
  pango_font_description_set_family(
      font, style.face == Face::digits ? "Plus Jakarta Sans, Inter, sans-serif"
                                       : "Inter, Plus Jakarta Sans, sans-serif");
  pango_font_description_set_weight(font, static_cast<PangoWeight>(style.weight));
  pango_font_description_set_absolute_size(font, std::max(style.size, 1.0) *
                                                     PANGO_SCALE);
  pango_layout_set_font_description(layout, font);
  pango_font_description_free(font);
  const auto length = std::min(
      text.size(), static_cast<std::size_t>(std::numeric_limits<int>::max()));
  // NOLINTNEXTLINE(bugprone-suspicious-stringview-data-usage)
  pango_layout_set_text(layout, text.data(), static_cast<int>(length));
  pango_layout_set_single_paragraph_mode(layout, TRUE);
  auto* attributes = pango_attr_list_new();
  if (style.face == Face::digits) {
    pango_attr_list_insert(attributes,
                           pango_attr_font_features_new("tnum=1, kern=1"));
  }
  if (style.spacing != 0.0) {
    const auto spacing =
        static_cast<int>(std::lround(style.spacing * style.size * PANGO_SCALE));
    pango_attr_list_insert(attributes, pango_attr_letter_spacing_new(spacing));
  }
  pango_layout_set_attributes(layout, attributes);
  pango_attr_list_unref(attributes);
  return layout;
}

Metrics Canvas::measure(std::string_view text, const TextStyle& style) const
{
  auto* pango = _layout(text, style);
  const auto size = _metrics(pango);
  g_object_unref(pango);
  return size;
}

void Canvas::text(std::string_view text, const TextPlacement& placement)
{
  const auto& style = placement.style;
  if (text.empty() || style.opacity <= 0.0) {
    return;
  }
  const Layout layout(_layout(text, style), g_object_unref);
  const auto metrics = _metrics(layout.get());
  auto x = placement.x;
  switch (placement.align) {
    case Align::center:
      x -= metrics.width / 2.0;
      break;
    case Align::right:
      x -= metrics.width;
      break;
    case Align::left:
      break;
  }
  const Ink ink = _ink(style.color, style.opacity);
  const std::unique_ptr<PangoLayoutIter, decltype(&pango_layout_iter_free)> iter(
      pango_layout_get_iter(layout.get()), pango_layout_iter_free);
  do {
    auto* run = pango_layout_iter_get_run_readonly(iter.get());
    if (run == nullptr) {
      continue;
    }
    PangoRectangle logical{};
    pango_layout_iter_get_run_extents(iter.get(), nullptr, &logical);
    const auto pen = x + (static_cast<double>(logical.x) / SCALE);
    const auto baseline =
        placement.baseline - metrics.baseline +
        (static_cast<double>(pango_layout_iter_get_run_baseline(iter.get())) /
         SCALE);
    _impl->draw(*run, {.x = pen, .baseline = baseline, .ink = ink});
  } while (pango_layout_iter_next_run(iter.get()) != 0);
}

void Canvas::line(const Stroke& stroke)
{
  if (stroke.thickness <= 0.0 || stroke.opacity <= 0.0) {
    return;
  }
  const auto [from, to, thickness, color, opacity] = stroke;
  const auto margin = (thickness / 2.0) + 1.0;
  const auto left = static_cast<int>(std::floor(std::min(from.x, to.x) - margin));
  const auto top = static_cast<int>(std::floor(std::min(from.y, to.y) - margin));
  const Bounds bounds{
      .left = left,
      .top = top,
      .width = static_cast<int>(std::ceil(std::max(from.x, to.x) + margin)) - left,
      .height =
          static_cast<int>(std::ceil(std::max(from.y, to.y) + margin)) - top};
  const LineImage key{
      .geometry = {from.x - left, from.y - top, to.x - left, to.y - top,
                   thickness},
      .ink = _ink(color, opacity)
  };
  const auto& asset =
      _impl->image(key, bounds, [&](cairo_t* context, CachedImage&) {
        _source(context, key.ink);
        cairo_set_line_width(context, thickness);
        cairo_set_line_cap(context, CAIRO_LINE_CAP_ROUND);
        cairo_move_to(context, key.geometry[0], key.geometry[1]);
        cairo_line_to(context, key.geometry[2], key.geometry[3]);
        cairo_stroke(context);
      });
  _impl->placements.push_back({.texture = asset.texture, .x = left, .y = top});
}

TextStyle Canvas::fit(std::string_view text, TextFit fit) const
{
  const auto measured = measure(text, fit.style);
  if (measured.width > fit.width && measured.width > 0.0) {
    fit.style.size *= fit.width / measured.width;
  }
  return fit.style;
}

ryx::Result<std::span<const Placement>, std::error_code> Canvas::finish() const
{
  if (_impl->status != CAIRO_STATUS_SUCCESS) {
    return ryx::err(cairo_error(_impl->status));
  }
  return ryx::ok(std::span<const Placement>{_impl->placements});
}

}
