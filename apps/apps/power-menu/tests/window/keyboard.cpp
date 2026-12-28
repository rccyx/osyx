#include "action/action.hpp"
#include "harness/check.hpp"
#include "window/overlay.hpp"

#include <QGuiApplication>
#include <QQuickItem>
#include <QString>
#include <QTest>
#include <Qt>

namespace {
QString _focused(const Overlay& overlay)
{
  const auto* item = overlay.window()->activeFocusItem();
  check(item != nullptr);
  return item->property("label").toString();
}

void _press(const Overlay& overlay, Qt::Key key)
{
  QTest::keyClick(overlay.window(), key);
}

void tab_stays_in_its_row()
{
  const Overlay overlay;
  for (const auto* next : {"Schedule", "After task", "Now"}) {
    _press(overlay, Qt::Key_Tab);
    check(_focused(overlay) == next);
  }
  _press(overlay, Qt::Key_Up);
  for (const auto* next : {"Suspend", "Hibernate", "Reboot", "Shutdown", "Lock"}) {
    _press(overlay, Qt::Key_Tab);
    check(_focused(overlay) == next);
  }
  QTest::keyClick(overlay.window(), Qt::Key_Backtab, Qt::ShiftModifier);
  check(_focused(overlay) == "Shutdown");
}

void down_reaches_the_open_panel_and_up_leaves_it()
{
  const Overlay overlay;
  _press(overlay, Qt::Key_Down);
  check(_focused(overlay) == "Now");
  _press(overlay, Qt::Key_Tab);
  _press(overlay, Qt::Key_Return);
  check(QTest::qWaitFor([&overlay] { return _focused(overlay) == "Minutes"; }));
  for (const auto* next : {"Seconds", "5m"}) {
    _press(overlay, Qt::Key_Tab);
    check(_focused(overlay) == next);
  }
  _press(overlay, Qt::Key_Up);
  check(_focused(overlay) == "Schedule");
  _press(overlay, Qt::Key_Down);
  check(_focused(overlay) == "Hours");
}

void arrows_move_between_and_along_the_rows()
{
  const Overlay overlay;
  _press(overlay, Qt::Key_Right);
  check(_focused(overlay) == "Schedule");
  _press(overlay, Qt::Key_Up);
  check(_focused(overlay) == "Lock");
  _press(overlay, Qt::Key_Left);
  check(_focused(overlay) == "Shutdown");
  _press(overlay, Qt::Key_Down);
  check(_focused(overlay) == "Now");
  _press(overlay, Qt::Key_Up);
  check(_focused(overlay) == "Shutdown");
}

void enter_presses_the_focused_button()
{
  Overlay overlay;
  _press(overlay, Qt::Key_Up);
  _press(overlay, Qt::Key_Right);
  _press(overlay, Qt::Key_Return);
  check(overlay.closes());
  check(overlay.menu().selected() == power::Action::suspend);
}

void holding_enter_never_confirms_a_shutdown()
{
  Overlay overlay;
  _press(overlay, Qt::Key_Up);
  _press(overlay, Qt::Key_Left);
  _press(overlay, Qt::Key_Return);
  QTest::simulateEvent(overlay.window(), true, Qt::Key_Return, Qt::NoModifier,
                       "\r", true);
  check(!overlay.menu().selected());
  check(overlay.menu().pending_action() == "shutdown");
}

void going_back_to_now_keeps_the_keyboard_working()
{
  Overlay overlay;
  overlay.menu().deferred()->setMode("schedule");
  check(QTest::qWaitFor([&overlay] {
    return overlay.window()->activeFocusItem()->objectName() == "minutesColumn";
  }));
  overlay.menu().deferred()->setMode("now");
  check(_focused(overlay) == "Now");
}
}

int main(int argc, char** argv)
{
  const QGuiApplication app(argc, argv);
  QGuiApplication::setQuitOnLastWindowClosed(false);
  tab_stays_in_its_row();
  down_reaches_the_open_panel_and_up_leaves_it();
  arrows_move_between_and_along_the_rows();
  enter_presses_the_focused_button();
  holding_enter_never_confirms_a_shutdown();
  going_back_to_now_keeps_the_keyboard_working();
}
