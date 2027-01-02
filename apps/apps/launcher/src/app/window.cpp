#include "app/window.hpp"

#include "config/config.hpp"
#include "icons/icons.hpp"
#include "icons/names.hpp"
#include "icons/pictures.hpp"
#include "settings/complaint.hpp"
#include "settings/failure.hpp"
#include "settings/theme.hpp"
#include "workspace/workspace.hpp"

#include <QDebug>
#include <QDir>
#include <QGuiApplication>
#include <QQmlApplicationEngine>
#include <QQmlEngine>
#include <QQuickWindow>
#include <QString>
#include <QUrl>
#include <QVariant>
#include <QVector>
#include <QtLogging>
#include <cstdlib>
#include <ryx/ryx.hpp>
#include <sysexits.h>
#include <utility>

namespace launcher {
namespace {

using osyx::settings::exits_with;

auto _load_window(QQmlApplicationEngine& engine)
{
  const QUrl source("qrc:/ui/Main.qml");
  return ryx::run<"WindowLoadFailed">(
             [&engine, source]() -> ryx::Result<QQuickWindow*, QString> {
               engine.load(source);
               const auto roots = engine.rootObjects();
               if (roots.size() != 1) {
                 return ryx::err(QStringLiteral("expected one root object"));
               }
               auto* window = qobject_cast<QQuickWindow*>(roots.front());
               if (window == nullptr) {
                 return ryx::err(QStringLiteral("root is not a window"));
               }
               return ryx::ok(window);
             })
      .msg<"can't load the window">()
      .ctx(source.toString());
}

auto _show(QQuickWindow& window, bool offscreen)
{
  return ryx::run<"EventLoopFailed">(
             [&window, offscreen]() -> ryx::Result<void, int> {
               if (offscreen) {
                 window.show();
               }
               else {
                 window.showFullScreen();
               }
               const auto status = QGuiApplication::exec();
               if (status != EXIT_SUCCESS) {
                 return ryx::err(status);
               }
               return ryx::ok();
             })
      .msg<"the Qt event loop exited with status">();
}

osyx::icons::Icons _icons()
{
  auto folders = osyx::icons::folders();
  osyx::icons::read_names(folders, [](const osyx::settings::Complaint& problem) {
    qWarning().noquote() << "launcher:" << problem.file + ":" << problem.reason;
  });
  return osyx::icons::Icons(folders);
}

int _display(WorkspaceConfig config, bool offscreen)
{
  Workspace workspace(std::move(config));
  QQuickWindow::setDefaultAlphaBuffer(true);
  QQmlApplicationEngine engine;
  osyx::icons::show_icons(engine, osyx::icons::folders());
  QQmlEngine::setObjectOwnership(&workspace, QQmlEngine::CppOwnership);
  engine.setInitialProperties({
      {"backend", QVariant::fromValue(&workspace)}
  });

  return _load_window(engine)
      .next(
          [offscreen](QQuickWindow* window) { return _show(*window, offscreen); })
      .match([] { return EX_OK; },
             ryx::on<"WindowLoadFailed">(exits_with(EX_SOFTWARE)),
             ryx::on<"EventLoopFailed">(exits_with(EX_SOFTWARE)));
}

int _open_themed(WorkspaceConfig& workspace, bool offscreen)
{
  return osyx::settings::load_theme(workspace.theme_path)
      .match(
          [&workspace, offscreen](const osyx::settings::Theme& theme) {
            workspace.theme = theme;
            return _display(std::move(workspace), offscreen);
          },
          ryx::on<"ThemeUnreadable">(exits_with(EX_IOERR)),
          ryx::on<"ThemeInvalid">(exits_with(EX_CONFIG)));
}

}

int open_window(bool offscreen)
{
  const QDir settings(QDir::home().filePath(".config/osyx/launcher"));
  const auto path = settings.filePath("config.toml");
  const auto invalid = [&path, offscreen](const auto& failure) {
    if (!offscreen) {
      osyx::settings::complain({.file = path, .reason = failure.cause});
    }
    return exits_with(EX_CONFIG)(failure);
  };
  return config::load_apps(path).match(
      [&settings, offscreen](QVector<App>& apps) {
        WorkspaceConfig workspace{.apps = std::move(apps),
                                  .icons = _icons(),
                                  .theme_path = settings.filePath("theme.toml"),
                                  .theme = {}};
        return _open_themed(workspace, offscreen);
      },
      ryx::on<"AppsUnreadable">(exits_with(EX_IOERR)),
      ryx::on<"AppsInvalid">(invalid));
}

}
