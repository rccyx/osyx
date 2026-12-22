#include "theme/theme.hpp"

#include "harness/check.hpp"

#include <format>
#include <string>
#include <string_view>

namespace {
std::string _theme(std::string_view texture)
{
  return std::format(R"([theme]
name = "sea-glass"
foreground = "#ffffff"
accent = "#00ff00"
muted = "#cccccc"
body = "#808080"
shade = "#000000"
{})",
                     texture);
}

void _fails_with(std::string_view input, std::string_view reason)
{
  const auto theme = plate::parse_theme(input);
  check(!theme.has_value());
  check(theme.error().reason.starts_with(reason));
}

void a_flavor_sets_its_colors_and_texture()
{
  const auto settings =
      plate::parse_theme(_theme("texture = \"/themes/sea-glass.glsl\""));
  check(settings.has_value());
  check(settings->theme.accent == plate::Color{.r = 0.0F, .g = 1.0F, .b = 0.0F});
  check(settings->texture == "/themes/sea-glass.glsl");
  check(plate::display_name(settings->theme.name) == "SEA GLASS");
}

void a_missing_texture_never_gets_a_default()
{
  _fails_with(_theme(""), "it has no texture");
}

void a_broken_flavor_is_rejected()
{
  _fails_with("not toml [", "");
  _fails_with("[theme]\nname = \"bare\"\n", "foreground, not a color");
}
}

int main()
{
  a_flavor_sets_its_colors_and_texture();
  a_missing_texture_never_gets_a_default();
  a_broken_flavor_is_rejected();
}
