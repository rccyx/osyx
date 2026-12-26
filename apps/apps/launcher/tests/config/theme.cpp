#include "config/config.hpp"
#include "harness/check.hpp"

#include <QByteArray>
#include <QColor>
#include <QDir>
#include <QString>
#include <ryx/ryx.hpp>

namespace {
auto _parse(const QByteArray& toml)
{
  return launcher::config::parse_theme({.path = "theme.toml", .bytes = toml});
}

void reads_all_six_colors()
{
  const auto theme = _parse(
      "[theme]\nbackground='#000000'\nsurface='#111111'\n"
      "foreground='#ffffff'\nmuted='#aaaaaa'\naccent='#22aa33'\n"
      "border='#888888'\n");
  check(theme.has_value());
  check(*theme == launcher::Theme{.background = QColor("#000000"),
                                  .surface = QColor("#111111"),
                                  .foreground = QColor("#ffffff"),
                                  .muted = QColor("#aaaaaa"),
                                  .accent = QColor("#22aa33"),
                                  .border = QColor("#888888")});
}

void rejects_a_theme_with_missing_colors()
{
  check(!_parse("[theme]\naccent='#22aa33'").has_value());
}

void rejects_a_color_with_a_trailing_newline()
{
  const auto theme = _parse(
      "[theme]\nbackground='#000000'\nsurface='#111111'\n"
      "foreground='#ffffff'\nmuted='#aaaaaa'\naccent=\"#22aa33\\n\"\n"
      "border='#888888'\n");
  check(!theme.has_value() && theme.error().contains("accent"));
}

void shipped_theme_is_valid()
{
  const QDir source(QStringLiteral(LAUNCHER_SOURCE_DIR));
  const ryx::Result theme =
      launcher::config::load_theme(source.filePath("config/theme.toml"));
  check(theme.has_value());
}
}

int main()
{
  reads_all_six_colors();
  rejects_a_theme_with_missing_colors();
  rejects_a_color_with_a_trailing_newline();
  shipped_theme_is_valid();
}
