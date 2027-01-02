#include "action/action.hpp"
#include "harness/check.hpp"
#include "window/overlay.hpp"

#include <QGuiApplication>
#include <QPoint>
#include <QTest>
#include <Qt>

namespace {
using power::Action;

void quick_actions_close_the_menu_on_one_click()
{
  for (const auto action : {Action::lock, Action::suspend, Action::hibernate}) {
    Overlay overlay;
    overlay.click(overlay.word(power::key(action)));
    check(overlay.closes());
    check(overlay.menu().selected() == action);
  }
}

void restart_and_shut_down_ask_first()
{
  for (const auto action : {Action::reboot, Action::shutdown}) {
    Overlay overlay;
    const auto* word = overlay.word(power::key(action));
    overlay.click(word);
    check(!overlay.menu().selected());
    check(word->property("asking").toBool());
    overlay.click(word);
    check(overlay.closes());
    check(overlay.menu().selected() == action);
  }
}

void question_goes_away_by_itself()
{
  Overlay overlay;
  const auto* word = overlay.word("shutdown");
  overlay.click(word);
  check(word->property("asking").toBool());
  check(QTest::qWaitFor([word] { return !word->property("asking").toBool(); }));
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

void resting_mouse_picks_nothing_until_it_moves()
{
  const Overlay overlay;
  const auto over = Overlay::middle(overlay.word("shutdown"));
  QTest::mouseMove(overlay.window(), over);
  check(overlay.chosen() == "lock");
  QTest::mouseMove(overlay.window(), over + QPoint(3, 0));
  check(overlay.chosen() == "shutdown");
}
}

int main(int argc, char** argv)
{
  const QGuiApplication app(argc, argv);
  QGuiApplication::setQuitOnLastWindowClosed(false);
  quick_actions_close_the_menu_on_one_click();
  restart_and_shut_down_ask_first();
  question_goes_away_by_itself();
  clicking_outside_does_nothing();
  resting_mouse_picks_nothing_until_it_moves();
}
