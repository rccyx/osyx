#include "app/app.hpp"

#include "app/window.hpp"
#include "config/config.hpp"
#include "diagnostic.hpp"

#include <QCoreApplication>
#include <QDir>
#include <QGuiApplication>
#include <QtCore/qtenvironmentvariables.h>
#include <QtLogging>
#include <ryx/ryx.hpp>
#include <sysexits.h>

namespace voice {
namespace {

using diagnostic::exits_with;

int _open(const QDir& recordings)
{
  return config::load_theme(config::folder() + "/theme.toml")
      .match(
          [&recordings](const Theme& theme) {
            return open_window({.recordings = recordings, .theme = theme});
          },
          ryx::on<"ThemeUnreadable">(exits_with(EX_CONFIG)),
          ryx::on<"ThemeInvalid">(exits_with(EX_CONFIG)));
}

}

int run(int argc, char** argv)
{
  if (argc != 1) {
    qCritical("usage: voice-recorder");
    return EX_USAGE;
  }
  if (qEnvironmentVariableIsEmpty("QT_QPA_PLATFORM")) {
    qputenv("QT_QPA_PLATFORM", "wayland");
  }
  const QGuiApplication app(argc, argv);
  QCoreApplication::setApplicationName("voice-recorder");
  QGuiApplication::setDesktopFileName("voice-recorder");
  return config::load_folder(config::folder() + "/config.toml")
      .match(_open, ryx::on<"ConfigUnreadable">(exits_with(EX_CONFIG)),
             ryx::on<"ConfigInvalid">(exits_with(EX_CONFIG)));
}

}
