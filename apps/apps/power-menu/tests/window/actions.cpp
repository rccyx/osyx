#include "action/action.hpp"
#include "harness/check.hpp"
#include "window/overlay.hpp"

#include <QGuiApplication>
#include <QPoint>
#include <QString>
#include <QTest>
#include <Qt>

namespace {
using power::Action;

void quick_actions_close_the_menu_on_one_click()
{
  for (const auto action : {Action::lock, Action::suspend, Action::hibernate}) {
    Overlay overlay;
    overlay.click(overlay.button(power::key(action)));
    check(overlay.closes());
    check(overlay.menu().selected() == action);
  }
}

void reboot_and_shutdown_ask_first()
{
  for (const auto action : {Action::reboot, Action::shutdown}) {
    Overlay overlay;
    const auto* button = overlay.button(power::key(action));
    overlay.click(button);
    check(!overlay.menu().selected());
    check(button->property("confirming").toBool());
    overlay.click(button);
    check(overlay.closes());
    check(overlay.menu().selected() == action);
  }
}

void question_goes_away_by_itself()
{
  Overlay overlay;
  const auto* button = overlay.button("shutdown");
  overlay.click(button);
  check(button->property("confirming").toBool());
  check(QTest::qWaitFor(
      [button] { return !button->property("confirming").toBool(); }));
  check(!overlay.menu().selected());
}

void escape_closes_without_an_action()
{
  Overlay overlay;
  QTest::keyClick(overlay.window(), Qt::Key_Escape);
  check(overlay.closes());
  check(!overlay.menu().selected());
}

void clicking_outside_does_nothing()
{
  const Overlay overlay;
  QTest::mouseClick(overlay.window(), Qt::LeftButton, Qt::NoModifier,
                    QPoint(5, 5));
  QTest::qWait(300);
  check(overlay.window()->isVisible());
}
}

int main(int argc, char** argv)
{
  const QGuiApplication app(argc, argv);
  QGuiApplication::setQuitOnLastWindowClosed(false);
  quick_actions_close_the_menu_on_one_click();
  reboot_and_shutdown_ask_first();
  question_goes_away_by_itself();
  escape_closes_without_an_action();
  clicking_outside_does_nothing();
}
