#include "app/window.hpp"

#include "action/action.hpp"
#include "action/hibernation.hpp"
#include "config/config.hpp"
#include "diagnostic.hpp"
#include "jobs/store.hpp"
#include "menu/menu.hpp"
#include "settings/live_theme.hpp"
#include "settings/theme.hpp"

#include <QDir>
#include <QGuiApplication>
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
using osyx::settings::LiveTheme;
using osyx::settings::Theme;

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

int _display(Menu& menu, const Theme& theme)
{
  LiveTheme colors(_theme_path(), theme);
  QQuickWindow::setDefaultAlphaBuffer(true);
  QQmlApplicationEngine engine;
  QQmlEngine::setObjectOwnership(&menu, QQmlEngine::CppOwnership);
  QQmlEngine::setObjectOwnership(&colors, QQmlEngine::CppOwnership);
  engine.setInitialProperties({
      {"backend", QVariant::fromValue(&menu)  },
      {"theme",   QVariant::fromValue(&colors)}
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
  const auto open = [&](const Theme& theme) {
    Menu menu({.can_hibernate = can_hibernate(), .store = jobs::Store(runtime)});
    const int status = _display(menu, theme);
    chosen = menu.selected();
    return status;
  };
  const auto open_themed = [&open](const config::Commands&) {
    return osyx::settings::load_theme(_theme_path())
        .match(open, ryx::on<"ThemeUnreadable">(exits_with(EX_CONFIG)),
               ryx::on<"ThemeInvalid">(exits_with(EX_CONFIG)));
  };
  return config::load_commands(config::folder() + "/config.toml")
      .match(open_themed, ryx::on<"CommandsUnreadable">(exits_with(EX_CONFIG)),
             ryx::on<"CommandsInvalid">(exits_with(EX_CONFIG)));
}

}
