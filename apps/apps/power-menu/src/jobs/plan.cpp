#include "jobs/plan.hpp"

#include "action/action.hpp"
#include "jobs/state.hpp"

#include <QDateTime>
#include <QDir>
#include <QJsonObject>
#include <QString>
#include <QUuid>
#include <QtTypes>
#include <optional>
#include <ryx/result.hpp>

namespace power::jobs {
namespace {

std::optional<Outcome> _outcome(const QString& name)
{
  if (name == "success") {
    return Outcome::success;
  }
  return name == "failure" ? std::optional(Outcome::failure) : std::nullopt;
}

bool _valid_trigger(const Plan& plan)
{
  return plan.task.isEmpty() ? plan.deadline > 0
                             : valid_id(plan.task) && plan.deadline == 0;
}

}

QString identifier()
{
  return QUuid::createUuid().toString(QUuid::WithoutBraces);
}

bool valid_id(const QString& id)
{
  const auto uuid = QUuid::fromString(id);
  return !uuid.isNull() && id == uuid.toString(QUuid::WithoutBraces);
}

ryx::Result<qint64, int> deadline(int seconds)
{
  if (seconds < 1 || seconds > LONGEST_WAIT) {
    return ryx::err(seconds);
  }
  const auto now = (QDateTime::currentMSecsSinceEpoch() + 999) / 1000;
  return ryx::ok(now + seconds);
}

ryx::Result<std::optional<Plan>, QString> parse_plan(const QJsonObject& saved)
{
  if (saved.isEmpty()) {
    return ryx::ok(std::nullopt);
  }
  const auto action = find_action(saved["action"].toString());
  const auto outcome = _outcome(saved["outcome"].toString());
  if (!action || !outcome) {
    return ryx::err(QStringLiteral("unknown action or outcome"));
  }
  const Plan plan{.id = saved["id"].toString(),
                  .action = *action,
                  .task = saved["task"].toString(),
                  .deadline = saved["deadline"].toInteger(),
                  .outcome = *outcome};
  if (!valid_id(plan.id)) {
    return ryx::err(QStringLiteral("invalid id"));
  }
  if (!_valid_trigger(plan)) {
    return ryx::err(QStringLiteral("expected either a task or a deadline"));
  }
  return ryx::ok(std::optional(plan));
}

ryx::Result<void, QString> save_plan(const QDir& directory, const Plan& plan)
{
  const bool on_failure = plan.outcome == Outcome::failure;
  return save_state(plan_path(directory),
                    {
                        {"id",       plan.id                           },
                        {"action",   key(plan.action)                  },
                        {"task",     plan.task                         },
                        {"deadline", plan.deadline                     },
                        {"outcome",  on_failure ? "failure" : "success"}
  });
}

ryx::Result<void, QString> clear_plan(const QDir& directory)
{
  return save_state(plan_path(directory), {});
}

}
