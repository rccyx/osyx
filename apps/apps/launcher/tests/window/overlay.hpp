#ifndef LAUNCHER_TESTS_OVERLAY_HPP
#define LAUNCHER_TESTS_OVERLAY_HPP

#include "config/config.hpp"
#include "harness/check.hpp"
#include "harness/file.hpp"
#include "icons/icons.hpp"
#include "icons/names.hpp"
#include "icons/pictures.hpp"
#include "workspace/workspace.hpp"

#include <QByteArray>
#include <QColor>
#include <QObject>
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
#include <QVector>

[[nodiscard]] inline QByteArray palette(const QByteArray& foreground)
{
  return "[theme]\nbackground='#000000'\nsurface='#111111'\nforeground='" +
         foreground + "'\nmuted='#aaaaaa'\naccent='#d7dce0'\nborder='#888888'\n";
}

[[nodiscard]] inline QVector<launcher::App> numbered_apps(int count)
{
  QVector<launcher::App> apps;
  for (int i = 1; i <= count; ++i) {
    apps.push_back(
        {QString("App %1").arg(i), "missing", {"/not-a-real-program"}, {}});
  }
  return apps;
}

class Overlay final
{
private:
  QTemporaryDir _directory;
  QStringList _warnings;
  launcher::Workspace _workspace;
  QQmlApplicationEngine _engine;
  QQuickWindow* _window{};

public:
  explicit Overlay(QVector<launcher::App> apps, const QString& icons =
                                                    {
  })
      : _workspace({.apps = std::move(apps),
                    .icons = osyx::icons::Icons({{.path = icons, .names = {}}}),
                    .theme_path = theme_path(),
                    .theme = {.background = "#000000",
                              .surface = "#111111",
                              .foreground = "#ffffff",
                              .muted = "#aaaaaa",
                              .accent = "#d7dce0",
                              .border = "#888888"}})
  {
    check(_directory.isValid());
    write_file(theme_path(), palette("#ffffff"));
    QObject::connect(&_engine, &QQmlApplicationEngine::warnings, &_engine,
                     [this](const QList<QQmlError>& errors) {
                       for (const auto& error : errors) {
                         _warnings.push_back(error.toString());
                       }
                     });
    osyx::icons::show_icons(_engine, {
                                         {.path = icons, .names = {}}
    });
    QQmlEngine::setObjectOwnership(&_workspace, QQmlEngine::CppOwnership);
    _engine.setInitialProperties({
        {"backend", QVariant::fromValue(&_workspace)}
    });
    _engine.load(QUrl("qrc:/ui/Main.qml"));
    check(_engine.rootObjects().size() == 1);
    _window = qobject_cast<QQuickWindow*>(_engine.rootObjects().front());
    check(_window != nullptr);
    _window->show();
    check(QTest::qWaitForWindowExposed(_window));
    check(
        QTest::qWaitFor([this] { return _window->property("opened").toBool(); }));
    settle("overlayEntrance");
  }
  ~Overlay()
  {
    check(_warnings.isEmpty());
  }
  Overlay(const Overlay&) = delete;
  Overlay& operator=(const Overlay&) = delete;
  Overlay(Overlay&&) = delete;
  Overlay& operator=(Overlay&&) = delete;

  [[nodiscard]] QString theme_path() const
  {
    return _directory.filePath("theme.toml");
  }
  [[nodiscard]] launcher::Workspace& workspace()
  {
    return _workspace;
  }
  [[nodiscard]] QQuickWindow* window() const
  {
    return _window;
  }
  [[nodiscard]] QQuickItem* item(const QString& name) const
  {
    auto* found = _window->findChild<QQuickItem*>(name);
    check(found != nullptr);
    return found;
  }
  void type(const char* text) const
  {
    for (const auto* key = text; *key != '\0'; ++key) {
      QTest::keyClick(_window, *key);
    }
  }
  void settle(const QString& animation) const
  {
    auto* running = _window->findChild<QObject*>(animation);
    check(running != nullptr);
    check(QTest::qWaitFor(
        [running] { return !running->property("running").toBool(); }));
  }
  [[nodiscard]] QString selected() const
  {
    const auto index = _workspace.selected();
    return index < 0 ? QString{}
                     : _workspace.tiles().at(index).toMap()["name"].toString();
  }
};

#endif
