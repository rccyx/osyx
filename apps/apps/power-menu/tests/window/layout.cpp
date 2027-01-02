#include "harness/check.hpp"
#include "window/overlay.hpp"

#include <QGuiApplication>
#include <QPointF>
#include <QQuickItem>
#include <QString>
#include <QStringList>
#include <QTest>
#include <cmath>

namespace {
QPointF _corner(const QQuickItem* item)
{
  return item->mapToScene(QPointF(0, 0));
}

void _check_words(const Overlay& overlay, const QStringList& order)
{
  const auto first = _corner(overlay.word(order.front()));
  auto expected = first.y();
  for (const auto& action : order) {
    const auto corner = _corner(overlay.word(action));
    check(corner.x() == first.x());
    check(std::abs(corner.y() - expected) < 1);
    expected += 80;
  }
  const auto middle = (first.y() + expected) / 2;
  check(std::abs(middle - 320) < 1);
}

void five_words_stand_under_each_other()
{
  const Overlay overlay;
  check(overlay.window()->title() == "power-menu");
  _check_words(overlay, {"lock", "suspend", "hibernate", "reboot", "shutdown"});
}

void without_hibernate_four_words_stay_in_the_middle()
{
  const Overlay overlay(false);
  check(overlay.word("hibernate") == nullptr);
  _check_words(overlay, {"lock", "suspend", "reboot", "shutdown"});
}

void words_make_room_for_the_timer()
{
  const Overlay overlay;
  const auto alone = _corner(overlay.word("lock"));
  overlay.open("Timer");
  check(QTest::qWaitFor([&overlay, alone] {
    return std::abs(alone.x() - _corner(overlay.word("lock")).x() - 360) < 1;
  }));
  const auto* side = overlay.find("objectName", "side");
  check(_corner(side).x() > _corner(overlay.word("lock")).x() + 340);
}
}

int main(int argc, char** argv)
{
  const QGuiApplication app(argc, argv);
  five_words_stand_under_each_other();
  without_hibernate_four_words_stay_in_the_middle();
  words_make_room_for_the_timer();
}
