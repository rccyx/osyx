#include "window/screen.hpp"

#include "card/pixels.hpp"
#include "icons/names.hpp"
#include "icons/pictures.hpp"

#include <LayerShellQt/window.h>
#include <QGuiApplication>
#include <QObject>
#include <QQmlEngine>
#include <QQuickWindow>
#include <QRectF>
#include <QString>
#include <QUrl>
#include <QVariant>
#include <Qt>
#include <QtCore/qtmetamacros.h>
#include <memory>

namespace notifications {
namespace {

QQuickWindow* _window(const QObject& root, const char* name)
{
  return root.property(name).value<QQuickWindow*>();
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

LayerShellQt::Window& _layer(QQuickWindow& window, const QString& name)
{
  using LayerShellQt::Window;
  constexpr int OVER_THE_BAR = -1;
  auto* layer = Window::get(&window);
  layer->setScope(name);
  layer->setExclusiveZone(OVER_THE_BAR);
  layer->setKeyboardInteractivity(Window::KeyboardInteractivityNone);
  _use_active_screen(*layer);
  return *layer;
}

}

Screen::Screen()
{
  QQuickWindow::setDefaultAlphaBuffer(true);
  _engine.addImageProvider(QStringLiteral("pixels"),
                           std::make_unique<Pixels>().release());
  osyx::icons::show_icons(_engine, osyx::icons::folders());
}

QQuickWindow& Screen::popups() const
{
  return *_popups;
}

QQuickWindow& Screen::center() const
{
  return *_center;
}

bool Screen::_load(Content content)
{
  QQmlEngine::setObjectOwnership(content.popups, QQmlEngine::CppOwnership);
  QQmlEngine::setObjectOwnership(content.center, QQmlEngine::CppOwnership);
  QQmlEngine::setObjectOwnership(content.theme, QQmlEngine::CppOwnership);
  QQmlEngine::setObjectOwnership(content.stone, QQmlEngine::CppOwnership);
  _engine.setInitialProperties({
      {"arrivals", QVariant::fromValue(content.popups)},
      {"history",  QVariant::fromValue(content.center)},
      {"theme",    QVariant::fromValue(content.theme) },
      {"stone",    QVariant::fromValue(content.stone) }
  });
  _engine.load(QUrl("qrc:/ui/Main.qml"));
  if (_engine.rootObjects().size() != 1) {
    return false;
  }
  const auto& root = *_engine.rootObjects().front();
  _popups = _window(root, "popups");
  _center = _window(root, "center");
  return _popups != nullptr && _center != nullptr;
}

void Screen::_put_on_top()
{
  using LayerShellQt::Window;
  connect(_popups, SIGNAL(touchableChanged()), this, SLOT(_touch_only_cards()));
  if (QGuiApplication::platformName() != "wayland") {
    return;
  }
  const auto everywhere = Window::Anchors(Window::AnchorTop) |
                          Window::AnchorBottom | Window::AnchorLeft |
                          Window::AnchorRight;
  auto& popups = _layer(*_popups, "notifications");
  popups.setLayer(Window::LayerTop);
  popups.setAnchors(Window::Anchors(Window::AnchorTop) | Window::AnchorBottom |
                    Window::AnchorRight);
  auto& center = _layer(*_center, "notifications-center");
  center.setLayer(Window::LayerOverlay);
  center.setAnchors(everywhere);
  center.setKeyboardInteractivity(Window::KeyboardInteractivityExclusive);
}

void Screen::_touch_only_cards() const
{
  _popups->setMask(_popups->property("touchable").toRectF().toAlignedRect());
}

}
