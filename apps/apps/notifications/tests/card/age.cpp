#include "card/age.hpp"

#include "harness/check.hpp"

#include <QDate>
#include <QDateTime>
#include <QTime>

namespace {
const QDateTime& _now()
{
  static const QDateTime now(QDate(2026, 12, 31), QTime(12, 0));
  return now;
}

void short_ages_use_one_unit()
{
  const auto now = _now().toSecsSinceEpoch();
  check(notifications::age(now, _now()) == "now");
  check(notifications::age(now - 9, _now()) == "now");
  check(notifications::age(now - 30, _now()) == "30s ago");
  check(notifications::age(now - 60, _now()) == "1m ago");
  check(notifications::age(now - 3600, _now()) == "1h ago");
  check(notifications::age(now - 2 * 86400, _now()) == "2d ago");
}

void a_clock_that_went_back_still_says_now()
{
  check(notifications::age(_now().toSecsSinceEpoch() + 500, _now()) == "now");
}

void days_follow_the_calendar()
{
  const auto day = [](int days) {
    return notifications::day(_now().addDays(-days).toSecsSinceEpoch(), _now());
  };
  check(day(0) == "Today");
  check(day(1) == "Yesterday");
  check(day(2) == "2 days ago");
  check(day(7) == "Last 7 days");
  check(day(30) == "Last 30 days");
  check(day(31) == "Older");
}

void last_night_is_yesterday_even_a_few_hours_later()
{
  const QDateTime morning(QDate(2026, 12, 31), QTime(1, 0));
  const auto night = morning.addSecs(-7200).toSecsSinceEpoch();
  check(notifications::day(night, morning) == "Yesterday");
}
}

int main()
{
  short_ages_use_one_unit();
  a_clock_that_went_back_still_says_now();
  days_follow_the_calendar();
  last_night_is_yesterday_even_a_few_hours_later();
}
