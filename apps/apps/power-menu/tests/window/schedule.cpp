#include "action/action.hpp"
#include "harness/check.hpp"
#include "jobs/plan.hpp"
#include "menu/menu.hpp"
#include "window/overlay.hpp"

#include <QCoreApplication>
#include <QDateTime>
#include <QGuiApplication>
#include <QPoint>
#include <QPointF>
#include <QQuickItem>
#include <QTest>
#include <QWheelEvent>
#include <Qt>

namespace {
void _turn(const Overlay& overlay, const QQuickItem* wheel, int notches)
{
  const QPointF at = Overlay::middle(wheel);
  QWheelEvent event(at, at, {}, QPoint(0, -120 * notches), Qt::NoButton,
                    Qt::NoModifier, Qt::NoScrollPhase, false);
  QCoreApplication::sendEvent(overlay.window(), &event);
}

void clock_starts_at_five_minutes_and_takes_presets()
{
  Overlay overlay;
  overlay.open("Timer");
  check(overlay.menu().deferred()->mode() == "schedule");
  check(overlay.menu().deferred()->duration() == 300);
  overlay.click(overlay.find("text", "1h"));
  check(overlay.menu().deferred()->duration() == 3600);
}

void arrows_reach_a_column_and_turn_it()
{
  Overlay overlay;
  overlay.open("Timer");
  overlay.press(Qt::Key_Right);
  overlay.press(Qt::Key_Right);
  overlay.press(Qt::Key_Down);
  check(overlay.menu().deferred()->minutes() == 6);
  check(overlay.chosen() == "lock");
  overlay.press(Qt::Key_Left);
  overlay.press(Qt::Key_Left);
  overlay.press(Qt::Key_Down);
  check(overlay.menu().deferred()->minutes() == 6);
  check(overlay.chosen() == "suspend");
}

void minutes_follow_the_wheel_and_typed_digits()
{
  Overlay overlay;
  overlay.open("Timer");
  _turn(overlay, overlay.find("objectName", "minutes"), 3);
  check(overlay.menu().deferred()->minutes() == 8);
  overlay.press(Qt::Key_4);
  overlay.press(Qt::Key_5);
  check(overlay.menu().deferred()->minutes() == 45);
  overlay.press(Qt::Key_Right);
  overlay.press(Qt::Key_3);
  check(overlay.menu().deferred()->seconds() == 3);
}

void minutes_go_around()
{
  Overlay overlay;
  overlay.open("Timer");
  _turn(overlay, overlay.find("objectName", "minutes"), -6);
  check(overlay.menu().deferred()->minutes() == 59);
  check(overlay.menu().deferred()->hours() == 0);
}

void dragged_number_follows_the_hand()
{
  Overlay overlay;
  overlay.open("Timer");
  const auto start = Overlay::middle(overlay.find("objectName", "minutes"));
  QTest::mousePress(overlay.window(), Qt::LeftButton, Qt::NoModifier, start);
  QTest::mouseMove(overlay.window(), start - QPoint(0, 140));
  check(overlay.menu().deferred()->minutes() == 7);
  QTest::qWait(150);
  QTest::mouseRelease(overlay.window(), Qt::LeftButton, Qt::NoModifier,
                      start - QPoint(0, 140));
  check(overlay.menu().deferred()->minutes() == 7);
}

void timer_at_zero_never_starts()
{
  Overlay overlay;
  overlay.open("Timer");
  overlay.menu().deferred()->setDuration(0);
  overlay.press(Qt::Key_Return);
  check(!overlay.menu().deferred()->has_plan());
  check(overlay.menu().deferred()->message() == "Choose a duration");
}

void impossible_times_are_ignored()
{
  Overlay overlay;
  overlay.menu().deferred()->setDuration(86399);
  overlay.menu().deferred()->setUnit(0, 24);
  overlay.menu().deferred()->setUnit(1, -1);
  overlay.menu().deferred()->setUnit(2, 60);
  overlay.menu().deferred()->setDuration(86400);
  check(overlay.menu().deferred()->duration() == 86399);
}

void pending_schedule_blocks_everything_until_cancelled()
{
  Overlay overlay;
  const power::jobs::Plan plan{.id = power::jobs::identifier(),
                               .action = power::Action::shutdown,
                               .task = {},
                               .deadline =
                                   QDateTime::currentSecsSinceEpoch() + 300};
  check(overlay.store().arm(plan).has_value());
  check(QTest::qWaitFor(
      [&overlay] { return overlay.menu().deferred()->has_plan(); }));
  check(overlay.menu().deferred()->mode() == "schedule");
  check(overlay.menu().deferred()->armed_action() == "shutdown");
  check(overlay.chosen() == "shutdown");
  overlay.menu().deferred()->setMode("now");
  overlay.menu().activate("lock");
  check(overlay.menu().deferred()->mode() == "schedule" &&
        !overlay.menu().selected());
  check(overlay.store().cancel(plan.id).has_value());
  check(QTest::qWaitFor(
      [&overlay] { return !overlay.menu().deferred()->has_plan(); }));
  check(overlay.menu().deferred()->mode() == "now");
}
}

int main(int argc, char** argv)
{
  const QGuiApplication app(argc, argv);
  clock_starts_at_five_minutes_and_takes_presets();
  arrows_reach_a_column_and_turn_it();
  minutes_follow_the_wheel_and_typed_digits();
  minutes_go_around();
  dragged_number_follows_the_hand();
  timer_at_zero_never_starts();
  impossible_times_are_ignored();
  pending_schedule_blocks_everything_until_cancelled();
}
