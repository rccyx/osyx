#ifndef CLOCK_UI_CAIRO_HPP
#define CLOCK_UI_CAIRO_HPP

#include <cairo.h>
#include <memory>
#include <system_error>

namespace clock_app::ui {
using CairoContext = std::unique_ptr<cairo_t, decltype(&cairo_destroy)>;

[[nodiscard]] CairoContext cairo_context(int width, int height);
[[nodiscard]] std::error_code cairo_error(cairo_status_t code);
}

#endif
