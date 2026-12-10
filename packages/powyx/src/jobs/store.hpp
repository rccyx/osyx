#ifndef POWYX_JOBS_STORE_HPP
#define POWYX_JOBS_STORE_HPP

#include "error.hpp"
#include "model/action.hpp"

#include <QDir>
#include <QJsonObject>
#include <QString>
#include <QStringList>
#include <QVariantList>
#include <cstdint>
#include <optional>

namespace jobs {

enum class Outcome : std::uint8_t
{
  success,
  failure
};

struct Plan
{
  QString id;
  model::Action action;
  QString task;
  qint64 deadline{};
  Outcome outcome{Outcome::success};
};

struct TaskResult
{
  int status{};
  std::optional<model::Action> action;
};

class Store
{
private:
  QDir _directory;

public:
  explicit Store(const QDir& directory);

  [[nodiscard]] static yx::Result<Store> open();
  [[nodiscard]] yx::Result<QVariantList> tasks() const;
  [[nodiscard]] yx::Result<std::optional<Plan>> pending() const;
  [[nodiscard]] yx::Result<void> arm(const Plan& plan) const;
  [[nodiscard]] yx::Result<void> cancel(const QString& id) const;
  [[nodiscard]] yx::Result<TaskResult> run(const QStringList& command) const;
  [[nodiscard]] yx::Result<std::optional<model::Action>> fire(const QString& id) const;

private:
  [[nodiscard]] yx::Result<std::optional<model::Action>>
  _complete(const QString& id, std::optional<Outcome> result) const;
};

[[nodiscard]] QString identifier();
[[nodiscard]] yx::Result<qint64> deadline(int seconds);

} // namespace jobs

#endif
