#include "theme/theme.hpp"

#include <algorithm>
#include <array>
#include <charconv>
#include <cstddef>
#include <filesystem>
#include <format>
#include <functional>
#include <ryx/result.hpp>
#include <string>
#include <string_view>
#include <system_error>
#include <toml++/toml.hpp> // IWYU pragma: keep
#include <utility>

namespace plate {
namespace {
using Table = toml::node_view<const toml::node>;

struct Paint
{
  std::string_view key;
  std::reference_wrapper<Color> color;
};

std::string_view _text(const Table& table, std::string_view key)
{
  return table[key].value_or(std::string_view{});
}

ryx::Result<Color, ThemeError> _color(std::string_view value)
{
  unsigned int rgb = 0;
  const auto digits = value.substr(std::min<std::size_t>(1, value.size()));
  const auto parsed =
      std::from_chars(digits.data(), digits.data() + digits.size(), rgb, 16);
  if (!value.starts_with('#') || digits.size() != 6 || parsed.ec != std::errc{} ||
      parsed.ptr != digits.data() + digits.size())
  {
    return ryx::err(ThemeError{std::format("not a color: {}", value)});
  }
  constexpr float channel_max = 255.0F;
  return ryx::ok(Color{.r = static_cast<float>((rgb >> 16U) & 255U) / channel_max,
                       .g = static_cast<float>((rgb >> 8U) & 255U) / channel_max,
                       .b = static_cast<float>(rgb & 255U) / channel_max});
}

ryx::Result<void, ThemeError> _paint(Theme& theme, const Table& table)
{
  const std::array paints{
      Paint{.key = "foreground", .color = theme.foreground},
      Paint{.key = "accent",     .color = theme.accent    },
      Paint{.key = "muted",      .color = theme.muted     },
      Paint{.key = "body",       .color = theme.body      },
      Paint{.key = "shade",      .color = theme.shade     }
  };
  for (const auto& [key, target] : paints) {
    const auto color = _color(_text(table, key));
    if (!color) {
      return ryx::err(
          ThemeError{std::format("{}, {}", key, color.error().reason)});
    }
    target.get() = *color;
  }
  return ryx::ok();
}

ryx::Result<std::filesystem::path, ThemeError> _texture(const Table& table)
{
  const auto file = _text(table, "texture");
  if (file.empty()) {
    return ryx::err(ThemeError{"it has no texture"});
  }
  return ryx::ok(std::filesystem::path(file));
}

}

const std::string& ThemeError::message() const
{
  return reason;
}

ryx::Result<Settings, ThemeError> parse_theme(std::string_view input)
{
  const auto parsed = toml::parse(input);
  if (!parsed) {
    return ryx::err(ThemeError{std::string(parsed.error().description())});
  }
  const auto table = parsed.table()["theme"];
  Settings settings;
  settings.theme.name = _text(table, "name");
  if (settings.theme.name.empty()) {
    return ryx::err(ThemeError{"it has no name"});
  }
  return _paint(settings.theme, table)
      .and_then([&table] { return _texture(table); })
      .transform([&settings](std::filesystem::path texture) {
        settings.texture = std::move(texture);
        return std::move(settings);
      });
}

std::string display_name(std::string_view flavor)
{
  std::string name(flavor);
  for (auto& letter : name) {
    if (letter == '-' || letter == '_') {
      letter = ' ';
    }
    else if (letter >= 'a' && letter <= 'z') {
      letter = static_cast<char>(letter - 'a' + 'A');
    }
  }
  return name;
}
}
