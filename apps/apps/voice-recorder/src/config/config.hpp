#ifndef VOICE_CONFIG_CONFIG_HPP
#define VOICE_CONFIG_CONFIG_HPP

#include "config/table.hpp"

#include <QByteArray>
#include <QColor>
#include <QDir>
#include <QString>
#include <ryx/ryx.hpp>

namespace voice {

struct Theme
{
  QColor background, surface, foreground, muted, accent, border;

  bool operator==(const Theme&) const = default;
};

}

namespace voice::config {

[[nodiscard]] inline QString folder()
{
  return QDir::home().filePath(".config/osyx/voice-recorder");
}

[[nodiscard]] ryx::Result<Theme, QString> parse_theme(const QByteArray& document);
[[nodiscard]] ryx::Result<QDir, QString> parse_folder(const QByteArray& document);

[[nodiscard]] inline auto load_theme(const QString& path)
{
  return ryx::run<"ThemeUnreadable">([path] { return read(path); })
      .msg<"can't read the theme">()
      .next<"ThemeInvalid">(parse_theme)
      .msg<"can't use the theme">()
      .ctx(path);
}

[[nodiscard]] inline auto load_folder(const QString& path)
{
  return ryx::run<"ConfigUnreadable">([path] { return read(path); })
      .msg<"can't read the config">()
      .next<"ConfigInvalid">(parse_folder)
      .msg<"can't use the config">()
      .ctx(path);
}

}

#endif
