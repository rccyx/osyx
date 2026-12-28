#include "action/action.hpp"
#include "harness/check.hpp"
#include "menu/selection.hpp"

#include <chrono>

namespace {
using power::Action;
using power::Selection;
using namespace std::chrono_literals;

void lock_suspend_and_hibernate_run_on_the_first_click()
{
  for (const auto action : {Action::lock, Action::suspend, Action::hibernate}) {
    Selection selection;
    check(selection.activate(action, 0ms) == action);
    check(!selection.pending());
  }
}

void reboot_and_shutdown_need_a_second_click()
{
  for (const auto action : {Action::reboot, Action::shutdown}) {
    Selection selection;
    check(!selection.activate(action, 0ms));
    check(selection.pending() == action);
    check(selection.activate(action, 3499ms) == action);
    check(!selection.pending());
  }
}

void late_second_click_asks_again()
{
  Selection selection;
  check(!selection.activate(Action::reboot, 0ms));
  selection.expire(3500ms);
  check(!selection.pending());
  check(!selection.activate(Action::reboot, 3500ms));
  check(!selection.activate(Action::reboot, 7001ms));
}

void another_action_takes_over_the_confirmation()
{
  Selection selection;
  check(!selection.activate(Action::reboot, 0ms));
  check(!selection.activate(Action::shutdown, 10ms));
  check(selection.pending() == Action::shutdown);
  check(selection.activate(Action::lock, 20ms) == Action::lock);
  check(!selection.pending());
}
}

int main()
{
  lock_suspend_and_hibernate_run_on_the_first_click();
  reboot_and_shutdown_need_a_second_click();
  late_second_click_asks_again();
  another_action_takes_over_the_confirmation();
}
