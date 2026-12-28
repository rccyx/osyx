#ifndef POWER_JOBS_SCHEDULE_HPP
#define POWER_JOBS_SCHEDULE_HPP

#include "action/action.hpp"
#include "jobs/plan.hpp"
#include "jobs/store.hpp"
#include "jobs/timer.hpp"

#include <QString>
#include <ryx/result.hpp>

namespace power::jobs {

struct Request
{
  Action action{};
  int duration{};
  QString task;
  Outcome outcome{Outcome::success};
};

[[nodiscard]] ryx::Result<void, QString> arm(const Store& store,
                                             const Request& request);

[[nodiscard]] inline auto disarm(const Store& store, const Plan& plan)
{
  return store.cancel(plan.id).transform([&plan] {
    if (plan.task.isEmpty()) {
      stop_timer(plan.id);
    }
  });
}

}

#endif
