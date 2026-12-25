#include "ui/cairo.hpp"

#include <string>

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
}
