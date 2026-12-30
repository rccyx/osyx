#include "app/window.hpp"

#include "config/config.hpp"
#include "icons/icons.hpp"
#include "settings/failure.hpp"
#include "settings/theme.hpp"
#include "workspace/workspace.hpp"

#include <QDir>
#include <QGuiApplication>
#include <QQmlApplicationEngine>
#include <QQmlEngine>
#include <QQuickWindow>
#include <QString>
#include <QUrl>
#include <QVariant>
#include <QVector>
#include <cstdlib>
#include <memory>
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

int _display(WorkspaceConfig config, bool offscreen)
{
  auto icons = std::make_unique<Icons>(config.icons);
  Workspace workspace(std::move(config));
  QQuickWindow::setDefaultAlphaBuffer(true);
  QQmlApplicationEngine engine;
  engine.addImageProvider("launcher-icons", icons.release());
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
  return config::load_apps(settings.filePath("config.toml"))
      .match(
          [&settings, offscreen](QVector<App>& apps) {
            WorkspaceConfig workspace{
                .apps = std::move(apps),
                .icons = {QDir::home().filePath(".config/osyx/icons"),
                          QDir::home().filePath(".local/share/osyx/icons")},
                .theme_path = settings.filePath("theme.toml"),
                .theme = {}
            };
            return _open_themed(workspace, offscreen);
          },
          ryx::on<"AppsUnreadable">(exits_with(EX_IOERR)),
          ryx::on<"AppsInvalid">(exits_with(EX_CONFIG)));
}

}
