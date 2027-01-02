#include "center/stack.hpp"

#include "card/card.hpp"
#include "harness/check.hpp"

#include <QDate>
#include <QDateTime>
#include <QList>
#include <QTime>
#include <QTimeZone>
#include <QtTypes>

namespace {
constexpr qint64 MINUTE = 60;
constexpr qint64 DAY = 24 * 60 * MINUTE;

QDateTime _noon()
{
  return {QDate(2026, 12, 31), QTime(12, 0), QTimeZone::utc()};
}

QList<notifications::Stack> _stack(const QList<qint64>& seconds_ago)
{
  QList<notifications::Card> cards;
  for (const auto ago : seconds_ago) {
    notifications::Card card;
    card.time = _noon().toSecsSinceEpoch() - ago;
    cards.append(card);
  }
  return notifications::stack_up(cards, _noon());
}

void a_stack_covers_two_minutes()
{
  const auto stacks = _stack({0, MINUTE, 2 * MINUTE, 3 * MINUTE, 4 * MINUTE});
  check(stacks.size() == 2);
  check(stacks.at(0).cards.size() == 2 && stacks.at(1).cards.size() == 3);
}

void an_older_day_is_one_stack()
{
  const auto stacks = _stack({DAY, DAY + 60 * MINUTE, DAY + 300 * MINUTE});
  check(stacks.size() == 1 && stacks.at(0).cards.size() == 3);
}

void a_stack_never_crosses_midnight()
{
  const auto midnight = 12 * 60 * MINUTE;
  check(_stack({midnight - 10, midnight + 10}).size() == 2);
}

void nothing_makes_no_stacks()
{
  check(_stack({}).isEmpty());
}
}

int main()
{
  a_stack_covers_two_minutes();
  an_older_day_is_one_stack();
  a_stack_never_crosses_midnight();
  nothing_makes_no_stacks();
}
