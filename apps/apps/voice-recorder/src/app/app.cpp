#include "app/app.hpp"

#include "app/window.hpp"
#include "config.hpp"
#include "settings/failure.hpp"
#include "settings/theme.hpp"

#include <QCoreApplication>
#include <QDir>
#include <QGuiApplication>
#include <QString>
#include <QtCore/qtenvironmentvariables.h>
#include <ryx/ryx.hpp>
#include <sysexits.h>

namespace voice {
namespace {

using osyx::settings::exits_with;

auto _check_arguments(int argc)
{
  return ryx::run<"InvalidArguments">([argc]() -> ryx::Result<void, QString> {
           if (argc != 1) {
             return ryx::err(QStringLiteral("it takes no arguments"));
           }
           return ryx::ok();
         })
      .msg<"usage: voice-recorder">();
}

auto _select_platform()
{
  return ryx::run<"PlatformSelectionFailed">([]() -> ryx::Result<void, QString> {
           if (qEnvironmentVariableIsEmpty("QT_QPA_PLATFORM") &&
               !qputenv("QT_QPA_PLATFORM", "wayland"))
           {
             return ryx::err(qt_error_string());
           }
           return ryx::ok();
         })
      .msg<"can't select the Wayland platform">();
}

int _open_with_theme(const QDir& recordings)
{
  return osyx::settings::load_theme(config::path("theme.toml"))
      .match(
          [&recordings](const osyx::settings::Theme& theme) {
            return open_window({.recordings = recordings, .theme = theme});
          },
          ryx::on<"ThemeUnreadable">(exits_with(EX_CONFIG)),
          ryx::on<"ThemeInvalid">(exits_with(EX_CONFIG)));
}

int _open()
{
  return config::load_folder().match(
      _open_with_theme, ryx::on<"ConfigUnreadable">(exits_with(EX_CONFIG)),
      ryx::on<"ConfigInvalid">(exits_with(EX_CONFIG)));
}

}

int run(int argc, char** argv)
{
  QCoreApplication::setApplicationName("voice-recorder");
  return _check_arguments(argc)
      .next(_select_platform)
      .match(
          [&] {
            const QGuiApplication app(argc, argv);
            QGuiApplication::setDesktopFileName("voice-recorder");
            return _open();
          },
          ryx::on<"InvalidArguments">(exits_with(EX_USAGE)),
          ryx::on<"PlatformSelectionFailed">(exits_with(EX_UNAVAILABLE)));
}

}
