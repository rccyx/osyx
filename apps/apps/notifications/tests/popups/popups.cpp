#include "popups/popups.hpp"

#include "harness/card.hpp"
#include "harness/check.hpp"

#include <QCoreApplication>
#include <QSignalSpy>
#include <QtTypes>

namespace {
void _fill(notifications::Popups& popups, quint32 count)
{
  for (quint32 id = 1; id <= count; ++id) {
    popups.show(card(id));
  }
}

void five_are_shown_and_the_rest_counted()
{
  notifications::Popups popups;
  _fill(popups, 8);
  check(popups.shown() == 5 && popups.more() == 3);
}

void the_newest_is_on_top_and_the_oldest_waits()
{
  notifications::Popups popups;
  _fill(popups, 6);
  const auto role = popups.roleNames().key("cardId");
  check(popups.data(popups.index(0), role).toUInt() == 6);
  check(popups.data(popups.index(4), role).toUInt() == 2);
}

void the_next_one_takes_a_free_place()
{
  notifications::Popups popups;
  _fill(popups, 6);
  popups.hide(2);
  check(popups.shown() == 5 && popups.more() == 0);
  popups.hide(1);
  check(popups.shown() == 4);
}

void a_waiting_card_can_leave_unseen()
{
  notifications::Popups popups;
  _fill(popups, 6);
  popups.hide(1);
  check(popups.shown() == 5 && popups.more() == 0);
}

void the_same_card_again_changes_in_place()
{
  notifications::Popups popups;
  _fill(popups, 2);
  const QSignalSpy changed(&popups, &QAbstractItemModel::dataChanged);
  popups.show(card(1));
  check(popups.shown() == 2 && changed.size() == 1);
}

void only_one_that_stays_says_how_old_it_is()
{
  notifications::Popups popups;
  auto staying = card(1);
  staying.stays = true;
  popups.show(staying);
  popups.show(card(2));
  const auto age = popups.roleNames().key("age");
  check(popups.data(popups.index(0), age).toString().isEmpty());
  check(popups.data(popups.index(1), age).toString() == "now");
  QSignalSpy changed(&popups, &QAbstractItemModel::dataChanged);
  check(changed.wait(3000));
}

void nothing_ticks_when_every_card_leaves_by_itself()
{
  notifications::Popups popups;
  _fill(popups, 2);
  QSignalSpy changed(&popups, &QAbstractItemModel::dataChanged);
  check(!changed.wait(1500));
}

void a_click_removes_it_and_tells_once()
{
  notifications::Popups popups;
  _fill(popups, 1);
  const QSignalSpy clicked(&popups, &notifications::Popups::clicked);
  popups.click(1);
  check(popups.shown() == 0 && clicked.size() == 1);
}

void a_dismissed_one_is_never_a_click()
{
  notifications::Popups popups;
  _fill(popups, 1);
  const QSignalSpy clicked(&popups, &notifications::Popups::clicked);
  const QSignalSpy dismissed(&popups, &notifications::Popups::dismissed);
  popups.dismiss(1);
  check(popups.shown() == 0 && clicked.isEmpty() && dismissed.size() == 1);
}

void clearing_lets_go_of_the_one_under_the_mouse()
{
  notifications::Popups popups;
  _fill(popups, 2);
  popups.hover(2, true);
  const QSignalSpy hovered(&popups, &notifications::Popups::hovered);
  popups.clear();
  check(popups.shown() == 0 && popups.more() == 0);
  check(hovered.size() == 1 && !hovered.at(0).at(1).toBool());
}
}

int main(int argc, char** argv)
{
  const QCoreApplication app(argc, argv);
  five_are_shown_and_the_rest_counted();
  the_newest_is_on_top_and_the_oldest_waits();
  the_next_one_takes_a_free_place();
  a_waiting_card_can_leave_unseen();
  the_same_card_again_changes_in_place();
  only_one_that_stays_says_how_old_it_is();
  nothing_ticks_when_every_card_leaves_by_itself();
  a_click_removes_it_and_tells_once();
  a_dismissed_one_is_never_a_click();
  clearing_lets_go_of_the_one_under_the_mouse();
}
