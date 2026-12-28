#include "jobs/schedule.hpp"

#include "diagnostic.hpp"
#include "jobs/plan.hpp"
#include "jobs/store.hpp"
#include "jobs/timer.hpp"

#include <QString>
#include <QtTypes>
#include <ryx/ryx.hpp>
#include <utility>

namespace power::jobs {
namespace {

using Armed = ryx::Result<void, QString>;

ryx::Result<Plan, int> _plan(const Request& request)
{
  Plan plan{.id = identifier(),
            .action = request.action,
            .task = request.task,
            .deadline = 0,
            .outcome = request.outcome};
  if (!plan.task.isEmpty()) {
    return ryx::ok(std::move(plan));
  }
  return deadline(request.duration).transform([&plan](qint64 due) {
    plan.deadline = due;
    return plan;
  });
}

Armed _start(const Store& store, const Plan& plan)
{
  if (!plan.task.isEmpty()) {
    return ryx::ok();
  }
  return start_timer(plan).transform_error([&](const QString& reason) {
    return store.cancel(plan.id) ? reason
                                 : reason + ", and the plan couldn't be cancelled";
  });
}

}

ryx::Result<void, QString> arm(const Store& store, const Request& request)
{
  return ryx::run<"DurationInvalid">([&request] { return _plan(request); })
      .msg<"choose a duration from 1s to 23h 59m 59s">()
      .next<"PlanRefused">([&store](const Plan& plan) {
        return store.arm(plan).transform([&plan] { return plan; });
      })
      .msg<"can't keep the plan">()
      .next<"TimerFailed">(
          [&store](const Plan& plan) { return _start(store, plan); })
      .msg<"can't start the timer">()
      .match([]() -> Armed { return ryx::ok(); },
             ryx::on<"DurationInvalid">([](const auto& failure) -> Armed {
               return ryx::err(diagnostic::text(failure.msg()));
             }),
             ryx::on<"PlanRefused">([](const auto& failure) -> Armed {
               return ryx::err(diagnostic::headline(failure.cause));
             }),
             ryx::on<"TimerFailed">([](const auto& failure) -> Armed {
               return ryx::err(diagnostic::describe(failure));
             }));
}

}
