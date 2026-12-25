#ifndef CLOCK_UI_CAIRO_HPP
#define CLOCK_UI_CAIRO_HPP

#include <cairo.h>
#include <system_error>

namespace clock_app::ui {
[[nodiscard]] std::error_code cairo_error(cairo_status_t code);
}

#endif
