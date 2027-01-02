#ifndef POWER_TESTS_OVERLAY_HPP
#define POWER_TESTS_OVERLAY_HPP

#include "action/action.hpp"
#include "harness/check.hpp"
#include "jobs/store.hpp"
#include "menu/menu.hpp"
#include "settings/live_theme.hpp"
#include "settings/theme.hpp"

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
  osyx::settings::LiveTheme _theme;
  power::Menu _menu;
  QQmlApplicationEngine _engine;
  QQuickWindow* _window{};

public:
  explicit Overlay(bool can_hibernate = true)
      : _theme(_directory.filePath("theme.toml"),
               osyx::settings::Theme{.background = "#101417",
                                     .surface = "#363b40",
                                     .foreground = "#f2f2f2",
                                     .muted = "#c3c5c8",
                                     .accent = "#d7dce0",
                                     .border = "#9da4ab"})
      , _menu({.can_hibernate = can_hibernate, .store = store()})
  {
    QObject::connect(&_engine, &QQmlApplicationEngine::warnings, &_engine,
                     [this](const QList<QQmlError>& errors) {
                       for (const auto& error : errors) {
                         _warnings.push_back(error.toString());
                       }
                     });
    QQmlEngine::setObjectOwnership(&_menu, QQmlEngine::CppOwnership);
    QQmlEngine::setObjectOwnership(&_theme, QQmlEngine::CppOwnership);
    _engine.setInitialProperties({
        {"backend", QVariant::fromValue(&_menu) },
        {"theme",   QVariant::fromValue(&_theme)}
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
  [[nodiscard]] QQuickItem* word(const QString& action) const
  {
    return find("action", action);
  }
  void click(const QQuickItem* item) const
  {
    check(item != nullptr);
    QTest::mouseClick(_window, Qt::LeftButton, Qt::NoModifier, middle(item));
  }
  [[nodiscard]] static QPoint middle(const QQuickItem* item)
  {
    return item->mapToScene(QPointF(item->width() / 2, item->height() / 2))
        .toPoint();
  }
  void press(Qt::Key key) const
  {
    QTest::keyClick(_window, key);
  }
  void open(const QString& tab) const
  {
    click(find("text", tab));
    check(QTest::qWaitFor([this] {
      const auto* side = find("objectName", "side");
      return side != nullptr && side->opacity() == 1;
    }));
  }
  [[nodiscard]] QString chosen() const
  {
    for (const auto& spec : power::ACTIONS) {
      const auto* item = word(power::key(spec.action));
      if (item != nullptr && item->property("chosen").toBool()) {
        return power::key(spec.action);
      }
    }
    return {};
  }
  [[nodiscard]] bool closes() const
  {
    return QTest::qWaitFor([this] { return !_window->isVisible(); });
  }
};

#endif
