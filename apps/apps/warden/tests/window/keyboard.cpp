#include "harness/check.hpp"
#include "harness/polkit.hpp"
#include "window/desk.hpp"

#include <QGuiApplication>
#include <QTest>
#include <Qt>
#include <QtNumeric>

namespace {
void _open_with_reader(Desk& desk)
{
  desk.line().add(request());
  desk.polkit().reader_is_ready();
  desk.wait_until_open();
}

bool _shows_field(const Desk& desk)
{
  return desk.item("password")->opacity() > 0;
}

void first_letter_opens_the_field_and_lands_in_it()
{
  Desk desk;
  _open_with_reader(desk);
  check(qFuzzyIsNull(desk.item("password")->opacity()));
  desk.press(Qt::Key_H);
  check(desk.typed() == "h" && !desk.polkit().idle());
  check(QTest::qWaitFor(
      [&desk] { return qFuzzyCompare(desk.item("password")->opacity(), 1.0); }));
}

void tab_goes_both_ways_and_empties_the_field()
{
  Desk desk;
  _open_with_reader(desk);
  desk.press(Qt::Key_Tab);
  desk.press(Qt::Key_H);
  check(desk.typed() == "h" && desk.polkit().count() == 1);
  desk.press(Qt::Key_Tab);
  check(desk.typed().isEmpty() && desk.polkit().count() == 1);
}

void backspace_deletes_first_and_then_goes_back()
{
  Desk desk;
  _open_with_reader(desk);
  desk.press(Qt::Key_H);
  check(QTest::qWaitFor([&desk] { return _shows_field(desk); }));
  desk.press(Qt::Key_Backspace);
  check(desk.typed().isEmpty() && _shows_field(desk));
  desk.press(Qt::Key_Backspace);
  check(QTest::qWaitFor([&desk] { return !_shows_field(desk); }));
}

void enter_sends_the_password_and_a_wrong_one_is_cleared()
{
  Desk desk;
  _open_with_reader(desk);
  desk.press(Qt::Key_H);
  desk.press(Qt::Key_I);
  desk.press(Qt::Key_Return);
  check(desk.polkit().last().password == "hi");
  desk.polkit().refuses_password();
  check(desk.typed().isEmpty());
}

void accepted_password_is_cleared_and_the_box_leaves()
{
  Desk desk;
  desk.line().add(request());
  desk.polkit().ends(false);
  desk.wait_until_open();
  desk.press(Qt::Key_H);
  desk.press(Qt::Key_Enter);
  desk.polkit().ends(true);
  check(desk.typed().isEmpty());
  check(QTest::qWaitFor([&desk] { return desk.window() == nullptr; }));
}

void escape_refuses_and_the_box_leaves()
{
  Desk desk;
  _open_with_reader(desk);
  desk.press(Qt::Key_Escape);
  check(desk.polkit().idle());
  check(QTest::qWaitFor([&desk] { return desk.window() == nullptr; }));
}
}

int main(int argc, char** argv)
{
  const QGuiApplication app(argc, argv);
  QGuiApplication::setQuitOnLastWindowClosed(false);
  first_letter_opens_the_field_and_lands_in_it();
  tab_goes_both_ways_and_empties_the_field();
  backspace_deletes_first_and_then_goes_back();
  enter_sends_the_password_and_a_wrong_one_is_cleared();
  accepted_password_is_cleared_and_the_box_leaves();
  escape_refuses_and_the_box_leaves();
}
