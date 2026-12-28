#include "harness/check.hpp"
#include "jobs/plan.hpp"

#include <QDateTime>

namespace {
void two_hours_from_now_is_two_hours_from_now()
{
  const auto now = QDateTime::currentSecsSinceEpoch();
  const auto due = power::jobs::deadline(7200);
  check(due && *due >= now + 7200 && *due <= now + 7202);
}

void only_one_second_to_almost_a_day_is_allowed()
{
  check(power::jobs::deadline(1).has_value());
  check(power::jobs::deadline(86399).has_value());
  check(!power::jobs::deadline(0));
  check(!power::jobs::deadline(-1));
  check(!power::jobs::deadline(86400));
}
}

int main()
{
  two_hours_from_now_is_two_hours_from_now();
  only_one_second_to_almost_a_day_is_allowed();
}
