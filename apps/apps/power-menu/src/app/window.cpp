#include "app/window.hpp"

#include "action/action.hpp"
#include "action/hibernation.hpp"
#include "config/config.hpp"
#include "diagnostic.hpp"
#include "jobs/store.hpp"
#include "menu/menu.hpp"

#include <QColor>
#include <QDir>
#include <QFileSystemWatcher>
#include <QGuiApplication>
#include <QObject>
#include <QQmlApplicationEngine>
#include <QQmlEngine>
#include <QQuickWindow>
#include <QString>
#include <QUrl>
#include <QVariant>
#include <cstdlib>
#include <optional>
#include <ryx/ryx.hpp>
#include <sysexits.h>

namespace power {
namespace {

using diagnostic::exits_with;

QString _theme_path()
{
  return config::folder() + "/theme.toml";
}

auto _load_window(QQmlApplicationEngine& engine)
{
  return ryx::run<"WindowLoadFailed">(
             [&engine]() -> ryx::Result<QQuickWindow*, QString> {
               engine.load(QUrl("qrc:/ui/Main.qml"));
               const auto roots = engine.rootObjects();
               auto* window = roots.size() == 1
                                  ? qobject_cast<QQuickWindow*>(roots.front())
                                  : nullptr;
               if (window == nullptr) {
                 return ryx::err(QStringLiteral("expected one window"));
               }
               return ryx::ok(window);
             })
      .msg<"can't load the window">();
}

auto _show(QQuickWindow& window)
{
  return ryx::run<"EventLoopFailed">([&window]() -> ryx::Result<void, int> {
           window.showFullScreen();
           const auto status = QGuiApplication::exec();
           if (status != EXIT_SUCCESS) {
             return ryx::err(status);
           }
           return ryx::ok();
         })
      .msg<"the Qt event loop exited with status">();
}

void _follow_theme(QFileSystemWatcher& watcher, Menu& menu)
{
  const auto path = _theme_path();
  watcher.addPaths({path, config::folder()});
  const auto reload = [&watcher, &menu, path] {
    watcher.addPath(path);
    if (const ryx::Result color = config::load_theme(path)) {
      menu.set_confirm_color(*color);
    }
  };
  QObject::connect(&watcher, &QFileSystemWatcher::fileChanged, &menu, reload);
  QObject::connect(&watcher, &QFileSystemWatcher::directoryChanged, &menu, reload);
}

int _display(Menu& menu)
{
  QFileSystemWatcher watcher;
  _follow_theme(watcher, menu);
  QQuickWindow::setDefaultAlphaBuffer(true);
  QQmlApplicationEngine engine;
  QQmlEngine::setObjectOwnership(&menu, QQmlEngine::CppOwnership);
  engine.setInitialProperties({
      {"backend", QVariant::fromValue(&menu)}
  });
  return _load_window(engine)
      .next([](QQuickWindow* window) { return _show(*window); })
      .match([] { return EX_OK; },
             ryx::on<"WindowLoadFailed">(exits_with(EX_SOFTWARE)),
             ryx::on<"EventLoopFailed">(exits_with(EX_SOFTWARE)));
}

}

int choose(const QDir& runtime, std::optional<Action>& chosen)
{
  const auto open = [&](const QColor& confirm) {
    Menu menu({.confirm = confirm,
               .can_hibernate = can_hibernate(),
               .store = jobs::Store(runtime)});
    const int status = _display(menu);
    chosen = menu.selected();
    return status;
  };
  const auto open_themed = [&open](const config::Commands&) {
    return config::load_theme(_theme_path())
        .match(open, ryx::on<"ThemeUnreadable">(exits_with(EX_CONFIG)),
               ryx::on<"ThemeInvalid">(exits_with(EX_CONFIG)));
  };
  return config::load_commands(config::folder() + "/config.toml")
      .match(open_themed, ryx::on<"CommandsUnreadable">(exits_with(EX_CONFIG)),
             ryx::on<"CommandsInvalid">(exits_with(EX_CONFIG)));
}

}
