#include "ui/cairo.hpp"

#include <cairo.h>
#include <memory>
#include <string>
#include <system_error>

namespace clock_app::ui {
namespace {
class CairoCategory final : public std::error_category
{
public:
  [[nodiscard]] const char* name() const noexcept override
  {
    return "cairo";
  }

  [[nodiscard]] std::string message(int code) const override
  {
    return cairo_status_to_string(static_cast<cairo_status_t>(code));
  }
};
}

std::error_code cairo_error(cairo_status_t code)
{
  static const CairoCategory category;
  return {static_cast<int>(code), category};
}

CairoContext cairo_context(int width, int height)
{
  const std::unique_ptr<cairo_surface_t, decltype(&cairo_surface_destroy)> surface(
      cairo_image_surface_create(CAIRO_FORMAT_ARGB32, width, height),
      cairo_surface_destroy);
  CairoContext context(cairo_create(surface.get()), cairo_destroy);
  cairo_set_antialias(context.get(), CAIRO_ANTIALIAS_BEST);
  auto* options = cairo_font_options_create();
  cairo_font_options_set_antialias(options, CAIRO_ANTIALIAS_GRAY);
  cairo_set_font_options(context.get(), options);
  cairo_font_options_destroy(options);
  return context;
}

}
