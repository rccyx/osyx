#ifndef WARDEN_APP_SETUP_HPP
#define WARDEN_APP_SETUP_HPP

#include <QDir>
#include <QGuiApplication>
#include <QString>
#include <QtLogging>
#include <ryx/ryx.hpp>
#include <sys/prctl.h>

namespace warden {

[[nodiscard]] inline auto protect_memory()
{
  return ryx::run<"MemoryUnprotected">([]() -> ryx::Result<void, QString> {
           if (prctl(PR_SET_DUMPABLE, 0, 0, 0, 0) != 0) {
             return ryx::err(qt_error_string());
           }
           return ryx::ok();
         })
      .msg<"can't keep other programs out of its memory">();
}

[[nodiscard]] inline auto check_platform()
{
  return ryx::run<"UnsupportedPlatform">([]() -> ryx::Result<void, QString> {
           const auto platform = QGuiApplication::platformName();
           if (platform != "wayland" && platform != "offscreen") {
             return ryx::err(platform);
           }
           return ryx::ok();
         })
      .msg<"Wayland required">();
}

[[nodiscard]] inline QString theme_path()
{
  return QDir::home().filePath(".config/osyx/warden/theme.toml");
}

}

#endif
