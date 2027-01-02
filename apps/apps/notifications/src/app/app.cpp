#include "app/app.hpp"

#include "app/desk.hpp"
#include "card/live_icons.hpp"
#include "herald/herald.hpp"
#include "icons/names.hpp"
#include "settings/failure.hpp"
#include "settings/live_theme.hpp"
#include "settings/theme.hpp"
#include "window/screen.hpp"
#include "window/stone.hpp"

#include <QCoreApplication>
#include <QDir>
#include <QGuiApplication>
#include <QObject>
#include <QStandardPaths>
#include <QString>
#include <Qt>
#include <QtCore/qtenvironmentvariables.h>
#include <ryx/ryx.hpp>
#include <sysexits.h>
#include <unistd.h>

namespace notifications {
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
      .msg<"usage: notifications">();
}

auto _check_platform()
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

QString _settings(const QString& file)
{
  const auto home =
      QStandardPaths::writableLocation(QStandardPaths::GenericConfigLocation);
  return QDir(home).filePath("osyx/notifications/" + file);
}

int _serve(osyx::settings::LiveTheme& theme)
{
  const LiveIcons icons(osyx::icons::folders());
  Herald herald(icons.icons());
  Desk desk(herald);
  Stone stone(_settings("picture.toml"));
  Screen screen;
  QObject::connect(&icons, &LiveIcons::changed, &herald,
                   [&herald, &icons] { herald.use(icons.icons()); });
  QObject::connect(&herald, &Herald::arrived, &stone, &Stone::refresh);
  QObject::connect(&herald, &Herald::toggled, &stone, &Stone::refresh);
  QObject::connect(&theme, &osyx::settings::LiveTheme::changed, &stone,
                   &Stone::refresh);
  QObject::connect(&herald, &Herald::left, QCoreApplication::instance(),
                   &QCoreApplication::quit, Qt::QueuedConnection);
  return screen
      .show({.popups = &desk.popups(),
             .center = &desk.center(),
             .theme = &theme,
             .stone = &stone})
      .next([&herald] { return herald.listen(STDIN_FILENO); })
      .match([] { return QGuiApplication::exec(); },
             ryx::on<"WindowLoadFailed">(exits_with(EX_SOFTWARE)),
             ryx::on<"HeraldMissing">(exits_with(EX_USAGE)));
}

int _serve_themed()
{
  const auto path = _settings("theme.toml");
  return osyx::settings::load_theme(path).match(
      [&path](const osyx::settings::Theme& theme) {
        osyx::settings::LiveTheme live(path, theme);
        return _serve(live);
      },
      ryx::on<"ThemeUnreadable">(exits_with(EX_IOERR)),
      ryx::on<"ThemeInvalid">(exits_with(EX_CONFIG)));
}

}

int run(int argc, char** argv)
{
  QCoreApplication::setApplicationName("notifications");
  return _check_arguments(argc).match(
      [&] {
        if (qEnvironmentVariableIsEmpty("QT_QPA_PLATFORM")) {
          qputenv("QT_QPA_PLATFORM", "wayland");
        }
        const QGuiApplication app(argc, argv);
        QGuiApplication::setQuitOnLastWindowClosed(false);
        return _check_platform().match(
            [] { return _serve_themed(); },
            ryx::on<"UnsupportedPlatform">(exits_with(EX_UNAVAILABLE)));
      },
      ryx::on<"InvalidArguments">(exits_with(EX_USAGE)));
}

}
