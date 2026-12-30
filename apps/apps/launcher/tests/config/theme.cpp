#include "settings/theme.hpp"

#include "harness/check.hpp"
#include "settings/live_theme.hpp"

#include <QByteArray>
#include <QColor>
#include <QCoreApplication>
#include <QDir>
#include <QString>
#include <ryx/ryx.hpp>

namespace {
auto _parse(const QByteArray& toml)
{
  return osyx::settings::parse_theme(toml);
}

void reads_all_six_colors()
{
  const auto theme = _parse(
      "[theme]\nbackground='#000000'\nsurface='#111111'\n"
      "foreground='#ffffff'\nmuted='#aaaaaa'\naccent='#22aa33'\n"
      "border='#888888'\n");
  check(theme.has_value());
  check(*theme == osyx::settings::Theme{.background = QColor("#000000"),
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

void leaves_danger_out_when_the_theme_has_none()
{
  const auto theme = _parse(
      "[theme]\nbackground='#000000'\nsurface='#111111'\n"
      "foreground='#ffffff'\nmuted='#aaaaaa'\naccent='#22aa33'\n"
      "border='#888888'\n");
  check(theme.has_value() && !theme->danger.has_value());
  const osyx::settings::LiveTheme look("/nowhere/theme.toml", *theme);
  check(!look.colors().contains("danger"));
}

void reads_the_danger_color()
{
  const auto theme = _parse(
      "[theme]\nbackground='#000000'\nsurface='#111111'\n"
      "foreground='#ffffff'\nmuted='#aaaaaa'\naccent='#22aa33'\n"
      "border='#888888'\ndanger='#ff5555'\n");
  check(theme.has_value() && theme->danger == QColor("#ff5555"));
  const osyx::settings::LiveTheme look("/nowhere/theme.toml", *theme);
  check(look.colors()["danger"].value<QColor>() == QColor("#ff5555"));
}

void rejects_an_invalid_danger_color()
{
  const auto theme = _parse(
      "[theme]\nbackground='#000000'\nsurface='#111111'\n"
      "foreground='#ffffff'\nmuted='#aaaaaa'\naccent='#22aa33'\n"
      "border='#888888'\ndanger='red'\n");
  check(!theme.has_value() && theme.error().contains("danger"));
}

void shipped_theme_is_valid()
{
  const QDir source(QStringLiteral(LAUNCHER_SOURCE_DIR));
  const ryx::Result theme =
      osyx::settings::load_theme(source.filePath("config/theme.toml"));
  check(theme.has_value());
}
}

int main(int argc, char** argv)
{
  const QCoreApplication app(argc, argv);
  reads_all_six_colors();
  rejects_a_theme_with_missing_colors();
  rejects_a_color_with_a_trailing_newline();
  leaves_danger_out_when_the_theme_has_none();
  reads_the_danger_color();
  rejects_an_invalid_danger_color();
  shipped_theme_is_valid();
}
