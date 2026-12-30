#include "screen/turn.hpp"

#include "harness/check.hpp"
#include "screen/view.hpp"

#include <QCoreApplication>
#include <QTemporaryDir>
#include <QtCore/qtenvironmentvariables.h>

namespace {
using warden::View;
using warden::screen::in_turn;
using warden::screen::turns;

View in_front()
{
  return View::in_front;
}

void second_box_waits_until_the_first_leaves()
{
  const auto first = turns();
  const auto second = turns();
  const auto sudo = in_turn(first, in_front);
  const auto gpg = in_turn(second, in_front);
  check(sudo() == View::in_front && gpg() == View::locked);
  check(sudo() == View::in_front);
  first->unlock();
  check(gpg() == View::in_front && sudo() == View::locked);
}

void hidden_box_never_takes_the_turn()
{
  const auto first = turns();
  const auto second = turns();
  check(in_turn(first, [] { return View::locked; })() == View::locked);
  check(in_turn(second, in_front)() == View::in_front);
}
}

int main(int argc, char** argv)
{
  const QTemporaryDir runtime;
  qputenv("XDG_RUNTIME_DIR", runtime.path().toUtf8());
  const QCoreApplication app(argc, argv);
  second_box_waits_until_the_first_leaves();
  hidden_box_never_takes_the_turn();
}
