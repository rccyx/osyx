#include "window/box.hpp"

#include "icons/names.hpp"
#include "icons/pictures.hpp"
#include "settings/failure.hpp"
#include "settings/live_theme.hpp"
#include "window/dialog.hpp"

#include <LayerShellQt/window.h>
#include <QCoreApplication>
#include <QDebug>
#include <QGuiApplication>
#include <QObject>
#include <QQmlApplicationEngine>
#include <QQmlEngine>
#include <QQuickWindow>
#include <QRectF>
#include <QString>
#include <QUrl>
#include <QVariant>
#include <Qt>
#include <QtLogging>
#include <memory>
#include <ryx/ryx.hpp>
#include <sysexits.h>

namespace warden {
namespace {

QQuickWindow* _veil(const QQuickWindow& window)
{
  return window.property("veil").value<QQuickWindow*>();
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
               if (window == nullptr || _veil(*window) == nullptr) {
                 return ryx::err(QStringLiteral("expected the box and its veil"));
               }
               return ryx::ok(window);
             })
      .msg<"can't show the box">();
}

template <typename Layer> void _use_active_screen(Layer& layer)
{
  if constexpr (requires { layer.setWantsToBeOnActiveScreen(true); }) {
    layer.setWantsToBeOnActiveScreen(true);
  }
  else {
    layer.setScreenConfiguration(Layer::ScreenFromCompositor);
  }
}

LayerShellQt::Window& _overlay(QQuickWindow& window, const QString& name)
{
  using LayerShellQt::Window;
  constexpr int OVER_THE_BAR = -1;
  auto* layer = Window::get(&window);
  layer->setScope(name);
  layer->setLayer(Window::LayerOverlay);
  layer->setExclusiveZone(OVER_THE_BAR);
  _use_active_screen(*layer);
  return *layer;
}

void _put_on_top(QQuickWindow& window)
{
  using LayerShellQt::Window;
  auto& behind = _overlay(*_veil(window), "warden-veil");
  behind.setAnchors(Window::Anchors(Window::AnchorTop) | Window::AnchorBottom |
                    Window::AnchorLeft | Window::AnchorRight);
  behind.setKeyboardInteractivity(Window::KeyboardInteractivityNone);

  auto& box = _overlay(window, "warden");
  box.setAnchors(Window::AnchorTop);
  box.setKeyboardInteractivity(Window::KeyboardInteractivityExclusive);
  window.setMask(window.property("touchable").toRectF().toRect());
}

}

Box::Box(osyx::settings::LiveTheme& theme)
    : _theme(&theme)
{
  QQuickWindow::setDefaultAlphaBuffer(true);
}

QQuickWindow* Box::window() const
{
  if (!_engine || _engine->rootObjects().isEmpty()) {
    return nullptr;
  }
  return qobject_cast<QQuickWindow*>(_engine->rootObjects().front());
}

void Box::open(Dialog* dialog)
{
  _engine = std::make_unique<QQmlApplicationEngine>();
  osyx::icons::show_icons(*_engine, osyx::icons::folders());
  QQmlEngine::setObjectOwnership(dialog, QQmlEngine::CppOwnership);
  QQmlEngine::setObjectOwnership(_theme, QQmlEngine::CppOwnership);
  _engine->setInitialProperties({
      {"backend", QVariant::fromValue(dialog)},
      {"theme",   QVariant::fromValue(_theme)}
  });
  _load_window(*_engine).match(
      [this](QQuickWindow* window) { _show(*window); },
      ryx::on<"WindowLoadFailed">([](const auto& failure) {
        qCritical().noquote() << QCoreApplication::applicationName() + ":"
                              << osyx::settings::describe(failure);
        QGuiApplication::exit(EX_SOFTWARE);
      }));
}

void Box::hide() const
{
  if (auto* shown = window()) {
    _veil(*shown)->hide();
    shown->hide();
  }
}

void Box::_show(QQuickWindow& window)
{
  if (QGuiApplication::platformName() == "wayland") {
    _put_on_top(window);
  }
  _veil(window)->show();
  window.show();
  connect(
      &window, &QQuickWindow::visibleChanged, this,
      [this](bool visible) {
        if (!visible) {
          _close();
        }
      },
      Qt::QueuedConnection);
}

void Box::_close()
{
  _engine.reset();
  Q_EMIT closed();
}

}
