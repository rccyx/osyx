#include "action/action.hpp"
#include "harness/check.hpp"
#include "window/overlay.hpp"

#include <QGuiApplication>
#include <QTest>
#include <Qt>

namespace {
void up_and_down_go_around_the_words()
{
  const Overlay overlay;
  check(overlay.chosen() == "lock");
  for (const auto* next : {"suspend", "hibernate", "reboot", "shutdown", "lock"}) {
    overlay.press(Qt::Key_Down);
    check(overlay.chosen() == next);
  }
  overlay.press(Qt::Key_Up);
  check(overlay.chosen() == "shutdown");
}

void tab_goes_around_the_modes()
{
  Overlay overlay;
  for (const auto* next : {"schedule", "task", "now"}) {
    overlay.press(Qt::Key_Tab);
    check(overlay.menu().deferred()->mode() == next);
  }
  QTest::keyClick(overlay.window(), Qt::Key_Backtab, Qt::ShiftModifier);
  check(overlay.menu().deferred()->mode() == "task");
}

void enter_runs_the_chosen_word()
{
  Overlay overlay;
  overlay.press(Qt::Key_Down);
  overlay.press(Qt::Key_Return);
  check(overlay.closes());
  check(overlay.menu().selected() == power::Action::suspend);
}

void holding_enter_never_confirms_a_shutdown()
{
  Overlay overlay;
  overlay.press(Qt::Key_Up);
  overlay.press(Qt::Key_Return);
  QTest::simulateEvent(overlay.window(), true, Qt::Key_Return, Qt::NoModifier,
                       "\r", true);
  check(!overlay.menu().selected());
  check(overlay.menu().pending_action() == "shutdown");
}

void another_word_takes_the_first_press_back()
{
  Overlay overlay;
  overlay.press(Qt::Key_Up);
  overlay.press(Qt::Key_Return);
  check(overlay.menu().pending_action() == "shutdown");
  overlay.press(Qt::Key_Up);
  check(overlay.chosen() == "reboot");
  check(overlay.menu().pending_action().isEmpty());
}

void escape_takes_the_first_press_back_then_closes()
{
  Overlay overlay;
  overlay.press(Qt::Key_Up);
  overlay.press(Qt::Key_Return);
  overlay.press(Qt::Key_Escape);
  check(overlay.menu().pending_action().isEmpty());
  check(overlay.window()->isVisible());
  overlay.press(Qt::Key_Escape);
  check(overlay.closes());
  check(!overlay.menu().selected());
}
}

int main(int argc, char** argv)
{
  const QGuiApplication app(argc, argv);
  QGuiApplication::setQuitOnLastWindowClosed(false);
  up_and_down_go_around_the_words();
  tab_goes_around_the_modes();
  enter_runs_the_chosen_word();
  holding_enter_never_confirms_a_shutdown();
  another_word_takes_the_first_press_back();
  escape_takes_the_first_press_back_then_closes();
}
