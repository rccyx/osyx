#ifndef WARDEN_TESTS_DESK_HPP
#define WARDEN_TESTS_DESK_HPP

#include "harness/check.hpp"
#include "harness/polkit.hpp"
#include "prompt/line.hpp"
#include "screen/view.hpp"
#include "settings/live_theme.hpp"
#include "window/box.hpp"

#include <QColor>
#include <QObject>
#include <QQuickItem>
#include <QQuickWindow>
#include <QString>
#include <QTemporaryDir>
#include <QTest>
#include <Qt>

class Desk final
{
private:
  QTemporaryDir _directory;
  osyx::settings::LiveTheme _theme{
      _directory.filePath("theme.toml"),
      {.background = QColor("#000000"),
                               .surface = QColor("#111111"),
                               .foreground = QColor("#ffffff"),
                               .muted = QColor("#aaaaaa"),
                               .accent = QColor("#d7dce0"),
                               .border = QColor("#888888"),
                               .danger = QColor("#ffa3a3")}
  };
  warden::View _view{warden::View::in_front};
  FakePolkit _polkit;
  warden::Line _line{_polkit.door(), [this] { return _view; }};
  warden::Box _box{_theme};

public:
  Desk()
  {
    QObject::connect(&_line, &warden::Line::opened, &_box, &warden::Box::open);
    QObject::connect(&_line, &warden::Line::withdrawn, &_box, &warden::Box::hide);
    QObject::connect(&_box, &warden::Box::closed, &_line, &warden::Line::advance);
  }
  [[nodiscard]] const FakePolkit& polkit() const
  {
    return _polkit;
  }
  void look(warden::View view)
  {
    _view = view;
  }
  [[nodiscard]] warden::Line& line()
  {
    return _line;
  }
  [[nodiscard]] QQuickWindow* window() const
  {
    return _box.window();
  }
  [[nodiscard]] QQuickItem* item(const QString& name) const
  {
    auto* found = window()->findChild<QQuickItem*>(name);
    check(found != nullptr);
    return found;
  }
  [[nodiscard]] QString typed() const
  {
    return item("password")->property("text").toString();
  }
  void wait_until_open() const
  {
    check(window() != nullptr && QTest::qWaitForWindowExposed(window()));
    check(QTest::qWaitFor([this] {
      return window()->property("opened").toBool() &&
             item("password")->hasActiveFocus();
    }));
  }
  void press(Qt::Key key) const
  {
    QTest::keyClick(window(), key);
  }
};

#endif
