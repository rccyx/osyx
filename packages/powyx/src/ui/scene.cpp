#include "ui/scene.hpp"

#include <QVariant>

namespace ui {

yx::Result<QQuickWindow*> load(QQmlApplicationEngine& engine, Controller& controller)
{
  QQmlEngine::setObjectOwnership(&controller, QQmlEngine::CppOwnership);
  engine.setInitialProperties({
      {QStringLiteral("backend"), QVariant::fromValue(&controller)}
  });
  engine.load(QUrl(QStringLiteral("qrc:/src/Main.qml")));

  if (engine.rootObjects().size() == 1) {
    auto* const window = qobject_cast<QQuickWindow*>(engine.rootObjects().front());
    if (window != nullptr) {
      return window;
    }
  }

  return std::unexpected(yx::Error{
      .code = yx::ErrorCode::display,
      .message = "cannot load powyx QML",
      .detail = "qrc:/src/Main.qml",
  });
}

} // namespace ui
