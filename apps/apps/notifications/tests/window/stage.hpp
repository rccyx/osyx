#ifndef NOTIFICATIONS_TESTS_STAGE_HPP
#define NOTIFICATIONS_TESTS_STAGE_HPP

#include "app/desk.hpp"
#include "center/center.hpp"
#include "harness/check.hpp"
#include "harness/item.hpp"
#include "harness/wire.hpp"
#include "herald/herald.hpp"
#include "icons/icons.hpp"
#include "settings/live_theme.hpp"
#include "window/screen.hpp"
#include "window/stone.hpp"

#include <QColor>
#include <QCoreApplication>
#include <QPoint>
#include <QPointF>
#include <QQuickWindow>
#include <QTemporaryDir>
#include <QTest>
#include <QWheelEvent>
#include <Qt>
#include <ryx/ryx.hpp>

struct Turn
{
  QPoint pixels;
  QPoint angle;
  Qt::ScrollPhase phase;
};

class Stage final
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
  Wire _wire;
  notifications::Herald _herald{osyx::icons::Icons()};
  notifications::Desk _desk{_herald};
  notifications::Stone _stone{_directory.filePath("picture.toml")};
  notifications::Screen _screen;

public:
  Stage()
  {
    const auto failed = [](const auto&) {
      return false;
    };
    check(_screen
              .show({.popups = &_desk.popups(),
                     .center = &_desk.center(),
                     .theme = &_theme,
                     .stone = &_stone})
              .next([this] { return _herald.listen(_wire.window()); })
              .match([] { return true; }, ryx::on<"WindowLoadFailed">(failed),
                     ryx::on<"HeraldMissing">(failed)));
  }
  [[nodiscard]] Wire& wire()
  {
    return _wire;
  }
  [[nodiscard]] QQuickWindow& popups() const
  {
    return _screen.popups();
  }
  [[nodiscard]] QQuickWindow& center() const
  {
    return _screen.center();
  }
  void open_center()
  {
    _wire.say(R"({"type":"center"})");
    check(_wire.hear() == "{\"type\":\"history\"}\n");
    _wire.say(R"({"type":"history","cards":[{"id":1,"title":"old"},)"
              R"({"id":2,"title":"new"}]})");
    check(QTest::qWaitForWindowExposed(&center()));
    check(QTest::qWaitFor([this] {
      const auto* list = find(center().contentItem(), "history");
      return list != nullptr && list->property("count").toInt() == 1;
    }));
    _desk.center().click(0);
    check(
        QTest::qWaitFor([this] { return list().property("count").toInt() == 2; }));
  }
  [[nodiscard]] notifications::Center& cards()
  {
    return _desk.center();
  }
  [[nodiscard]] QQuickItem& list() const
  {
    auto* found = find(center().contentItem(), "history");
    check(found != nullptr);
    return *found;
  }
  void turn(const Turn& turn) const
  {
    const QPointF newest(list().width() / 2, 80);
    this->turn(turn, list().mapToScene(newest));
  }
  void turn(const Turn& turn, QPointF place) const
  {
    QWheelEvent event(place, center().mapToGlobal(place), turn.pixels, turn.angle,
                      Qt::NoButton, Qt::NoModifier, turn.phase, false);
    QCoreApplication::sendEvent(&center(), &event);
  }
  void press(Qt::Key key) const
  {
    QTest::keyClick(&center(), key);
  }
};

#endif
