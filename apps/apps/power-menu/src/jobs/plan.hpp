#ifndef POWER_JOBS_PLAN_HPP
#define POWER_JOBS_PLAN_HPP

#include "action/action.hpp"
#include "jobs/state.hpp"

#include <QDir>
#include <QJsonObject>
#include <QString>
#include <QtTypes>
#include <cstdint>
#include <optional>
#include <ryx/ryx.hpp>

namespace power::jobs {

inline constexpr int LONGEST_WAIT = (24 * 60 * 60) - 1;

enum class Outcome : std::uint8_t
{
  success,
  failure
};

struct Plan
{
  QString id;
  Action action{};
  QString task;
  qint64 deadline{};
  Outcome outcome{Outcome::success};
};

[[nodiscard]] QString identifier();
[[nodiscard]] bool valid_id(const QString& id);
[[nodiscard]] ryx::Result<qint64, int> deadline(int seconds);

[[nodiscard]] ryx::Result<std::optional<Plan>, QString>
parse_plan(const QJsonObject& saved);
[[nodiscard]] ryx::Result<void, QString> save_plan(const QDir& directory,
                                                   const Plan& plan);
[[nodiscard]] ryx::Result<void, QString> clear_plan(const QDir& directory);

[[nodiscard]] inline QString plan_path(const QDir& directory)
{
  return directory.filePath("plan.json");
}

[[nodiscard]] inline auto load_plan(const QDir& directory)
{
  return load_state(plan_path(directory))
      .next<"PlanInvalid">(parse_plan)
      .msg<"the saved plan is broken">();
}

}

#endif
