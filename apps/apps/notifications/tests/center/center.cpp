#include "center/center.hpp"

#include "harness/card.hpp"
#include "harness/check.hpp"

#include <QCoreApplication>
#include <QSignalSpy>

namespace {
void _open(notifications::Center& center)
{
  center.toggle();
  center.fill({card(1), card(2), card(3)});
  center.click(0);
}

quint32 _id(const notifications::Center& center, int row)
{
  return center.data(center.index(row), center.roleNames().key("cardId")).toUInt();
}

void opening_asks_for_the_history_and_shows_the_newest_first()
{
  notifications::Center center;
  const QSignalSpy wanted(&center, &notifications::Center::wanted);
  _open(center);
  check(wanted.size() == 1 && center.is_open() && center.is_filled());
  check(center.rowCount() == 3 && _id(center, 0) == 3);
}

void a_click_opens_a_stack_and_fold_closes_it()
{
  notifications::Center center;
  const QSignalSpy clicked(&center, &notifications::Center::clicked);
  center.toggle();
  center.fill({card(1), card(2), card(3)});
  check(center.rowCount() == 1 && _id(center, 0) == 3);
  center.click(0);
  check(center.rowCount() == 3 && clicked.isEmpty());
  center.fold(2);
  check(center.rowCount() == 1 && _id(center, 0) == 3);
}

void removing_a_stack_removes_all_of_it()
{
  notifications::Center center;
  const QSignalSpy removed(&center, &notifications::Center::removed);
  center.toggle();
  center.fill({card(1), card(2), card(3)});
  center.remove(0);
  check(center.rowCount() == 0 && removed.size() == 3);
}

void a_hidden_card_can_leave_a_folded_stack()
{
  notifications::Center center;
  auto passing = card(2);
  passing.kept = false;
  center.toggle();
  center.fill({card(1), passing});
  center.hide(2);
  check(center.rowCount() == 1 && _id(center, 0) == 1);
}

void a_new_card_joins_the_newest_stack()
{
  notifications::Center center;
  center.toggle();
  center.fill({card(1), card(2)});
  center.add(card(3));
  check(center.rowCount() == 1 && _id(center, 0) == 3);
  center.click(0);
  center.add(card(4));
  check(center.rowCount() == 4 && _id(center, 0) == 4);
}

void a_new_card_after_a_while_starts_a_stack()
{
  notifications::Center center;
  center.toggle();
  center.fill({card(1, 600)});
  center.add(card(2));
  check(center.rowCount() == 2 && _id(center, 0) == 2);
}

void a_late_history_is_ignored_once_closed()
{
  notifications::Center center;
  center.toggle();
  center.toggle();
  center.fill({card(1)});
  check(!center.is_open() && center.rowCount() == 0);
}

void a_click_and_a_delete_say_different_things()
{
  notifications::Center center;
  _open(center);
  const QSignalSpy clicked(&center, &notifications::Center::clicked);
  const QSignalSpy removed(&center, &notifications::Center::removed);
  center.click(0);
  center.remove(0);
  check(clicked.size() == 1 && clicked.at(0).at(0).toUInt() == 3);
  check(removed.size() == 1 && removed.at(0).at(0).toUInt() == 2);
  check(center.rowCount() == 1);
}

void nothing_picked_means_nothing_happens()
{
  notifications::Center center;
  _open(center);
  center.click(-1);
  center.remove(3);
  check(center.rowCount() == 3);
}

void clearing_empties_it_and_tells_once()
{
  notifications::Center center;
  _open(center);
  const QSignalSpy cleared(&center, &notifications::Center::cleared);
  center.clear();
  check(center.rowCount() == 0 && cleared.size() == 1);
}

void only_a_card_that_isnt_kept_leaves_by_itself()
{
  notifications::Center center;
  _open(center);
  auto passing = card(4);
  passing.kept = false;
  center.add(passing);
  center.hide(4);
  center.hide(1);
  check(center.rowCount() == 3);
}

void the_cards_are_forgotten_only_after_it_closed()
{
  notifications::Center center;
  _open(center);
  center.forget();
  check(center.rowCount() == 3);
  center.close();
  center.forget();
  check(center.rowCount() == 0);
}
}

int main(int argc, char** argv)
{
  const QCoreApplication app(argc, argv);
  opening_asks_for_the_history_and_shows_the_newest_first();
  a_click_opens_a_stack_and_fold_closes_it();
  removing_a_stack_removes_all_of_it();
  a_hidden_card_can_leave_a_folded_stack();
  a_new_card_joins_the_newest_stack();
  a_new_card_after_a_while_starts_a_stack();
  a_late_history_is_ignored_once_closed();
  a_click_and_a_delete_say_different_things();
  nothing_picked_means_nothing_happens();
  clearing_empties_it_and_tells_once();
  only_a_card_that_isnt_kept_leaves_by_itself();
  the_cards_are_forgotten_only_after_it_closed();
}
