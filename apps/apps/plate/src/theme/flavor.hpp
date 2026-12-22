#ifndef PLATE_THEME_FLAVOR_HPP
#define PLATE_THEME_FLAVOR_HPP

#include "theme/file.hpp"
#include "theme/theme.hpp"

#include <filesystem>
#include <ryx/ryx.hpp>
#include <string>
#include <utility>

namespace plate {
[[nodiscard]] inline auto load_settings(std::filesystem::path path)
{
  return ryx::run<"FlavorUnreadable">([path] { return read_text(path); })
      .msg<"can't read the flavor">()
      .next<"FlavorInvalid">(parse_theme)
      .msg<"can't use this flavor">()
      .ctx(std::move(path));
}

[[nodiscard]] inline auto load_texture(const Settings& settings)
{
  return ryx::run<"TextureUnreadable">([settings] {
           return read_text(settings.texture).transform([&](std::string source) {
             auto theme = settings.theme;
             theme.texture = std::move(source);
             return theme;
           });
         })
      .msg<"can't read the texture">()
      .ctx(settings.texture);
}

[[nodiscard]] inline auto load_flavor(const std::filesystem::path& folder)
{
  return load_settings(folder / "theme.toml").next(load_texture);
}
}

#endif
