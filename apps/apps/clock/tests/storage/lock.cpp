#include "storage/lock.hpp"

#include "harness/check.hpp"
#include "storage/scenario.hpp"
#include "storage/storage.hpp"

namespace {
using namespace clock_app;

void second_clock_cannot_open_the_same_state()
{
  const Scratch scratch;
  Store first;
  Store second;
  check(first.open(scratch.path(), StoreAccess::interactive).has_value());
  check(!second.open(scratch.path(), StoreAccess::interactive));
}

void closing_the_clock_lets_another_one_open()
{
  const Scratch scratch;
  {
    Store first;
    check(first.open(scratch.path(), StoreAccess::interactive).has_value());
  }
  Store second;
  check(second.open(scratch.path(), StoreAccess::interactive).has_value());
}

void released_lock_can_be_taken()
{
  const Scratch scratch;
  Lock first(scratch.path());
  Lock second(scratch.path());
  check(first.acquire(false).value_or(false));
  check(!second.acquire(false).value_or(true));
  check(first.release().has_value());
  check(second.acquire(false).value_or(false));
}
}

int main()
{
  second_clock_cannot_open_the_same_state();
  closing_the_clock_lets_another_one_open();
  released_lock_can_be_taken();
}
