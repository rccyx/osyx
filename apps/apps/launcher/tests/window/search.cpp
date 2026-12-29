#include "harness/check.hpp"
#include "window/overlay.hpp"

#include <QGuiApplication>
#include <QSignalSpy>
#include <QTest>
#include <Qt>

namespace {
void typing_selects_the_best_match()
{
  Overlay overlay({
      {"Figma", "missing", {"/not-a-real-program"}, {}},
      {"Gmail", "missing", {"/not-a-real-program"}, {}}
  });
  overlay.type("gma");
  check(overlay.workspace().count() == 2 && overlay.selected() == "Gmail");
}

void typing_searches_from_any_page()
{
  Overlay overlay(numbered_apps(22));
  overlay.workspace().goTo(1);
  overlay.type("22");
  check(overlay.workspace().page() == 0 && overlay.selected() == "App 22");
}

void tab_goes_through_the_results()
{
  Overlay overlay({
      {"Figma", "missing", {"/not-a-real-program"}, {}},
      {"Gmail", "missing", {"/not-a-real-program"}, {}}
  });
  overlay.type("gma");
  QTest::keyClick(overlay.window(), Qt::Key_Tab);
  check(overlay.selected() == "Figma");
  QTest::keyClick(overlay.window(), Qt::Key_Backtab, Qt::ShiftModifier);
  check(overlay.selected() == "Gmail");
}

void tab_on_the_last_result_of_a_page_opens_the_next_page()
{
  Overlay overlay(numbered_apps(19));
  overlay.type("app");
  for (int i = 0; i < 9; ++i) {
    QTest::keyClick(overlay.window(), Qt::Key_Tab);
  }
  check(overlay.workspace().page() == 1 && overlay.workspace().selected() == 0);
}

void shift_tab_on_the_first_result_goes_to_the_last()
{
  Overlay overlay(numbered_apps(19));
  overlay.type("app");
  QTest::keyClick(overlay.window(), Qt::Key_Backtab, Qt::ShiftModifier);
  check(overlay.workspace().page() == 2 && overlay.workspace().selected() == 0);
}

void enter_launches_the_selected_result()
{
  Overlay overlay({
      {"Apple Notes",  "missing", {"/not-a-real-program"}, {}},
      {"Apple Photos", "missing", {"/not-a-real-program"}, {}}
  });
  overlay.type("apple");
  QTest::keyClick(overlay.window(), Qt::Key_Tab);
  QTest::keyClick(overlay.window(), Qt::Key_Return);
  check(overlay.workspace().error().startsWith("can't open: Apple Photos:"));
}

void failed_launch_keeps_the_window_open()
{
  Overlay overlay(numbered_apps(1));
  const QSignalSpy closed(&overlay.workspace(),
                          &launcher::Workspace::closeRequested);
  QTest::keyClick(overlay.window(), Qt::Key_Return);
  check(!overlay.workspace().error().isEmpty() && closed.isEmpty());
}

void typing_again_clears_the_launch_error()
{
  Overlay overlay(numbered_apps(1));
  QTest::keyClick(overlay.window(), Qt::Key_Return);
  check(!overlay.workspace().error().isEmpty());
  overlay.type("a");
  check(overlay.workspace().error().isEmpty());
}

void enter_without_a_match_launches_nothing()
{
  Overlay overlay(numbered_apps(3));
  overlay.type("zzz");
  QTest::keyClick(overlay.window(), Qt::Key_Return);
  check(overlay.workspace().selected() == -1);
  check(overlay.workspace().error().isEmpty());
}

void clearing_the_search_brings_every_app_back()
{
  Overlay overlay(numbered_apps(22));
  overlay.type("22");
  QTest::keyClick(overlay.window(), Qt::Key_A, Qt::ControlModifier);
  QTest::keyClick(overlay.window(), Qt::Key_Backspace);
  check(overlay.workspace().count() == 22 && overlay.workspace().featured());
  check(overlay.workspace().selected() == -1);
}
}

int main(int argc, char** argv)
{
  const QGuiApplication app(argc, argv);
  typing_selects_the_best_match();
  typing_searches_from_any_page();
  tab_goes_through_the_results();
  tab_on_the_last_result_of_a_page_opens_the_next_page();
  shift_tab_on_the_first_result_goes_to_the_last();
  enter_launches_the_selected_result();
  failed_launch_keeps_the_window_open();
  typing_again_clears_the_launch_error();
  enter_without_a_match_launches_nothing();
  clearing_the_search_brings_every_app_back();
}
