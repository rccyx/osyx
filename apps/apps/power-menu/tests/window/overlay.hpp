#ifndef POWER_TESTS_OVERLAY_HPP
#define POWER_TESTS_OVERLAY_HPP

#include "harness/check.hpp"
#include "jobs/store.hpp"
#include "menu/menu.hpp"

#include <QDir>
#include <QList>
#include <QPoint>
#include <QPointF>
#include <QQmlApplicationEngine>
#include <QQmlEngine>
#include <QQmlError>
#include <QQuickItem>
#include <QQuickWindow>
#include <QString>
#include <QStringList>
#include <QTemporaryDir>
#include <QTest>
#include <QUrl>
#include <QVariant>

class Overlay final
{
private:
  QTemporaryDir _directory;
  QStringList _warnings;
  power::Menu _menu;
  QQmlApplicationEngine _engine;
  QQuickWindow* _window{};

public:
  explicit Overlay(bool can_hibernate = true)
      : _menu({.confirm = "#E7BE5B",
               .can_hibernate = can_hibernate,
               .store = store()})
  {
    QObject::connect(&_engine, &QQmlApplicationEngine::warnings, &_engine,
                     [this](const QList<QQmlError>& errors) {
                       for (const auto& error : errors) {
                         _warnings.push_back(error.toString());
                       }
                     });
    QQmlEngine::setObjectOwnership(&_menu, QQmlEngine::CppOwnership);
    _engine.setInitialProperties({
        {"backend", QVariant::fromValue(&_menu)}
    });
    _engine.load(QUrl("qrc:/ui/Main.qml"));
    check(_engine.rootObjects().size() == 1);
    _window = qobject_cast<QQuickWindow*>(_engine.rootObjects().front());
    check(_window != nullptr);
    _window->show();
    check(QTest::qWaitForWindowExposed(_window));
    auto* entrance = _window->findChild<QObject*>("entrance");
    check(entrance != nullptr);
    check(QTest::qWaitFor([this, entrance] {
      return _window->property("opened").toBool() &&
             !entrance->property("running").toBool();
    }));
  }
  ~Overlay()
  {
    check(_warnings.isEmpty());
  }
  Overlay(const Overlay&) = delete;
  Overlay& operator=(const Overlay&) = delete;
  Overlay(Overlay&&) = delete;
  Overlay& operator=(Overlay&&) = delete;

  [[nodiscard]] power::jobs::Store store() const
  {
    return power::jobs::Store(QDir(_directory.path()));
  }
  [[nodiscard]] power::Menu& menu()
  {
    return _menu;
  }
  [[nodiscard]] QQuickWindow* window() const
  {
    return _window;
  }
  [[nodiscard]] QQuickItem* find(const char* property, const QString& value) const
  {
    QList<QQuickItem*> left{_window->contentItem()};
    while (!left.isEmpty()) {
      auto* item = left.takeLast();
      if (item->isVisible() && item->property(property).toString() == value) {
        return item;
      }
      left.append(item->childItems());
    }
    return nullptr;
  }
  [[nodiscard]] QQuickItem* button(const QString& action) const
  {
    return find("action", action);
  }
  void click(const QQuickItem* item) const
  {
    check(item != nullptr);
    const auto half = item->width() / 2;
    const auto middle =
        item->property("action").isValid() ? half : item->height() / 2;
    QTest::mouseClick(_window, Qt::LeftButton, Qt::NoModifier,
                      item->mapToScene(QPointF(half, middle)).toPoint());
  }
  [[nodiscard]] bool closes() const
  {
    return QTest::qWaitFor([this] { return !_window->isVisible(); });
  }
};

#endif
