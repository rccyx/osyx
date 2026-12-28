#include "jobs/store.hpp"

#include "action/action.hpp"
#include "jobs/plan.hpp"
#include "jobs/task.hpp"

#include <QDateTime>
#include <QDir>
#include <QString>
#include <optional>
#include <ryx/result.hpp>

namespace power::jobs {

Store::Store(const QDir& directory)
    : _directory(directory)
{
}

Store::Saved Store::_refuse_second(const std::optional<Plan>& previous)
{
  if (previous) {
    return ryx::err(previous->id);
  }
  return ryx::ok();
}

Store::Saved Store::_check_deadline(const Plan& plan)
{
  if (plan.task.isEmpty() && plan.deadline <= QDateTime::currentSecsSinceEpoch()) {
    return ryx::err(plan.id);
  }
  return ryx::ok();
}

Store::Saved Store::_check_task(const Plan& plan) const
{
  if (!plan.task.isEmpty() && !running(_directory, plan.task)) {
    return ryx::err(plan.task);
  }
  return ryx::ok();
}

Store::Pending Store::_drop_ended(const std::optional<Plan>& plan) const
{
  if (!plan || plan->task.isEmpty() || running(_directory, plan->task)) {
    return ryx::ok(plan);
  }
  return clear_plan(_directory).transform([] { return std::optional<Plan>{}; });
}

Store::Claimed Store::_claim_due(const std::optional<Plan>& plan,
                                 const QString& id) const
{
  if (!plan || plan->id != id || !plan->task.isEmpty() ||
      plan->deadline > QDateTime::currentSecsSinceEpoch())
  {
    return ryx::ok(std::nullopt);
  }
  return clear_plan(_directory).transform([&plan] {
    return std::optional(plan->action);
  });
}

ryx::Result<TaskEnd, QString> Store::_claim_after(const std::optional<Plan>& plan,
                                                  const Task& task) const
{
  TaskEnd end{.status = task.status(), .action = std::nullopt};
  if (!plan || plan->task != task.id()) {
    return ryx::ok(end);
  }
  if (task.outcome() == plan->outcome) {
    end.action = plan->action;
  }
  return clear_plan(_directory).transform([&end] { return end; });
}

}
