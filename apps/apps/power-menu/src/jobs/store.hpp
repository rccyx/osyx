#ifndef POWER_JOBS_STORE_HPP
#define POWER_JOBS_STORE_HPP

#include "action/action.hpp"
#include "jobs/plan.hpp"
#include "jobs/state.hpp"
#include "jobs/task.hpp"

#include <QDir>
#include <QString>
#include <QStringList>
#include <optional>
#include <ryx/ryx.hpp>

namespace power::jobs {

struct TaskEnd
{
  int status{};
  std::optional<Action> action;
};

class Store final
{
private:
  using Saved = ryx::Result<void, QString>;
  using Claimed = ryx::Result<std::optional<Action>, QString>;
  using Pending = ryx::Result<std::optional<Plan>, QString>;

  QDir _directory;

  [[nodiscard]] auto _open() const
  {
    return lock_state(_directory).next([this](const Lock&) {
      return load_plan(_directory);
    });
  }

public:
  explicit Store(const QDir& directory);

  [[nodiscard]] auto tasks() const
  {
    return list_tasks(_directory);
  }

  [[nodiscard]] auto pending() const
  {
    ryx::Result plan =
        _open()
            .next<"PlanUnsaved">([this](const std::optional<Plan>& saved) {
              return _drop_ended(saved);
            })
            .msg<"can't save the plan">();
    return plan;
  }

  [[nodiscard]] auto arm(const Plan& plan) const
  {
    ryx::Result armed =
        _open()
            .next<"PlanExists">(_refuse_second)
            .msg<"cancel the pending action first">()
            .next<"TimePassed">([&plan] { return _check_deadline(plan); })
            .msg<"the scheduled time has passed">()
            .next<"TaskGone">([this, &plan] { return _check_task(plan); })
            .msg<"the selected task is no longer running">()
            .next<"PlanUnsaved">(
                [this, &plan] { return save_plan(_directory, plan); })
            .msg<"can't save the plan">();
    return armed;
  }

  [[nodiscard]] auto cancel(const QString& id) const
  {
    ryx::Result cancelled =
        _open()
            .next<"PlanUnsaved">([this, &id](const std::optional<Plan>& plan) {
              return plan && plan->id == id ? clear_plan(_directory)
                                            : Saved(ryx::ok());
            })
            .msg<"can't save the plan">();
    return cancelled;
  }

  [[nodiscard]] auto fire(const QString& id) const
  {
    ryx::Result fired =
        _open()
            .next<"PlanUnsaved">([this, &id](const std::optional<Plan>& plan) {
              return _claim_due(plan, id);
            })
            .msg<"can't save the plan">();
    return fired;
  }

  [[nodiscard]] auto run(const QStringList& command) const
  {
    Task task(_directory);
    ryx::Result end =
        ryx::run<"TaskUnclaimed">([&task] { return task.claim(); })
            .msg<"can't register the task">()
            .next<"TaskNotStarted">(
                [&task, &command] { return task.start(command); })
            .msg<"can't start the task">()
            .next<"TaskUnlisted">(
                [&task, &command] { return task.follow(command); })
            .msg<"can't show the task in the menu">()
            .next([this] { return lock_state(_directory); })
            .next<"TaskStillListed">(
                [&task](const Lock&) { return task.unlist(); })
            .msg<"can't remove the task from the menu">()
            .next([this] { return load_plan(_directory); })
            .next<"PlanUnsaved">([this, &task](const std::optional<Plan>& plan) {
              return _claim_after(plan, task);
            })
            .msg<"can't save the plan">();
    return end;
  }

private:
  [[nodiscard]] static ryx::Result<void, QString>
  _refuse_second(const std::optional<Plan>& previous);
  [[nodiscard]] static ryx::Result<void, QString>
  _check_deadline(const Plan& plan);
  [[nodiscard]] Saved _check_task(const Plan& plan) const;
  [[nodiscard]] Pending _drop_ended(const std::optional<Plan>& plan) const;
  [[nodiscard]] Claimed _claim_due(const std::optional<Plan>& plan,
                                   const QString& id) const;
  [[nodiscard]] ryx::Result<TaskEnd, QString>
  _claim_after(const std::optional<Plan>& plan, const Task& task) const;
};

}

#endif
