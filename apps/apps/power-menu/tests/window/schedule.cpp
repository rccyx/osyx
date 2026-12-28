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
QQuickItem* _open_minutes(const Overlay& overlay)
{
  overlay.click(overlay.find("label", "Schedule"));
  auto* minutes = overlay.window()->findChild<QQuickItem*>("minutesColumn");
  check(minutes != nullptr);
  check(QTest::qWaitFor([minutes] { return minutes->hasActiveFocus(); }));
  QTest::qWait(400);
  return minutes;
}

void clock_starts_at_five_minutes_and_takes_presets()
{
  Overlay overlay;
  static_cast<void>(_open_minutes(overlay));
  check(overlay.menu().deferred()->mode() == "schedule");
  check(overlay.menu().deferred()->duration() == 300);
  overlay.click(overlay.find("label", "1h"));
  check(overlay.menu().deferred()->duration() == 3600);
}

void minutes_follow_the_wheel_and_the_keyboard()
{
  Overlay overlay;
  const auto* minutes = _open_minutes(overlay);
  const auto middle =
      minutes->mapToScene(QPointF(minutes->width() / 2, minutes->height() / 2));
  QWheelEvent wheel(middle, middle, {}, QPoint(0, -360), Qt::NoButton,
                    Qt::NoModifier, Qt::NoScrollPhase, false);
  QCoreApplication::sendEvent(overlay.window(), &wheel);
  check(overlay.menu().deferred()->minutes() == 8);
  QTest::keyClick(overlay.window(), Qt::Key_Down);
  check(overlay.menu().deferred()->minutes() == 9);
  QTest::keyClick(overlay.window(), Qt::Key_4);
  QTest::keyClick(overlay.window(), Qt::Key_5);
  check(overlay.menu().deferred()->minutes() == 45);
  QTest::keyClick(overlay.window(), Qt::Key_Right);
  QTest::keyClick(overlay.window(), Qt::Key_3);
  check(overlay.menu().deferred()->seconds() == 3);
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
  minutes_follow_the_wheel_and_the_keyboard();
  impossible_times_are_ignored();
  pending_schedule_blocks_everything_until_cancelled();
}
