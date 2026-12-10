#include "jobs/store.hpp"

#include <QDateTime>
#include <QFile>
#include <QJsonDocument>
#include <QLockFile>
#include <QProcess>
#include <QSaveFile>
#include <QStandardPaths>
#include <QUuid>
#include <algorithm>
#include <chrono>
#include <unistd.h>

namespace jobs {

namespace {

yx::Error _error(const QString& message, const QString& detail)
{
  return {.code = yx::ErrorCode::deferred,
          .message = message.toStdString(),
          .detail = detail.toStdString()};
}

yx::Result<QJsonObject> _read(const QString& path)
{
  QFile file(path);
  if (!file.exists()) {
    return QJsonObject{};
  }
  if (!file.open(QIODevice::ReadOnly)) {
    return std::unexpected(_error("cannot read deferred state", file.errorString()));
  }
  QJsonParseError error{};
  const auto doc = QJsonDocument::fromJson(file.readAll(), &error);
  if (error.error != QJsonParseError::NoError || !doc.isObject()) {
    return std::unexpected(_error("invalid deferred state", path));
  }
  return doc.object();
}

yx::Result<void> _write(const QString& path, const QJsonObject& value)
{
  QSaveFile file(path);
  const auto bytes = QJsonDocument(value).toJson(QJsonDocument::Compact);
  if (!file.open(QIODevice::WriteOnly) || file.write(bytes) != bytes.size() || !file.commit()) {
    return std::unexpected(_error("cannot save deferred state", file.errorString()));
  }
  return {};
}

bool _valid_id(const QString& id)
{
  return !QUuid::fromString(id).isNull() && id == QUuid(id).toString(QUuid::WithoutBraces);
}

yx::Result<std::optional<Plan>> _pending(const QDir& dir)
{
  const auto data = _read(dir.filePath("plan.json"));
  if (!data) {
    return std::unexpected(data.error());
  }
  if (data->isEmpty()) {
    return std::nullopt;
  }
  const auto id = data->value("id").toString();
  const auto task = data->value("task").toString();
  const auto due = data->value("deadline").toInteger();
  const auto key = data->value("action").toString();
  const auto outcome =
      data->contains("outcome") ? data->value("outcome").toString() : QString("success");
  if (outcome != "success" && outcome != "failure") {
    return std::unexpected(_error("invalid task outcome", outcome));
  }
  const auto* const spec = std::find_if(
      model::ACTIONS.begin(), model::ACTIONS.end(),
      [&key](const model::ActionSpec& item) { return key == QString::fromUtf8(item.key); });
  if (!_valid_id(id) || spec == model::ACTIONS.end() ||
      (task.isEmpty() ? due <= 0 : (!_valid_id(task) || due != 0)))
  {
    return std::unexpected(_error("invalid deferred plan", key));
  }
  return Plan{.id = id,
              .action = spec->action,
              .task = task,
              .deadline = due,
              .outcome = outcome == "failure" ? Outcome::failure : Outcome::success};
}

bool _active(const QDir& dir, const QString& id)
{
  if (!_valid_id(id) || !QFile::exists(dir.filePath(id + ".json"))) {
    return false;
  }
  QLockFile lock(dir.filePath(id + ".lock"));
  lock.setStaleLockTime(0);
  return !lock.tryLock(0) && lock.error() == QLockFile::LockFailedError;
}

yx::Result<void> _clear(const QDir& dir)
{
  return _write(dir.filePath("plan.json"), {});
}

} // namespace

Store::Store(const QDir& directory)
    : _directory(directory)
{
}

yx::Result<Store> Store::open()
{
  const auto path = QStandardPaths::writableLocation(QStandardPaths::RuntimeLocation);
  if (path.isEmpty()) {
    return std::unexpected(_error("cannot locate runtime directory", "XDG_RUNTIME_DIR"));
  }
  QDir dir(path);
  if (!dir.mkpath("powyx-jobs") || !dir.cd("powyx-jobs")) {
    return std::unexpected(_error("cannot create job directory", path));
  }
  return Store(dir);
}

QString identifier()
{
  return QUuid::createUuid().toString(QUuid::WithoutBraces);
}

yx::Result<qint64> deadline(int seconds)
{
  if (seconds < 1 || seconds > 86399) {
    return std::unexpected(_error("choose a duration from 1s to 23h 59m 59s", {}));
  }
  return ((QDateTime::currentMSecsSinceEpoch() + 999) / 1000) + seconds;
}

yx::Result<QVariantList> Store::tasks() const
{
  QVariantList tasks;
  for (const auto& file : _directory.entryList({"*.json"}, QDir::Files)) {
    const auto id = file.chopped(5);
    if (!_active(_directory, id)) {
      continue;
    }
    const auto data = _read(_directory.filePath(file));
    if (!data) {
      return std::unexpected(data.error());
    }
    if (data->isEmpty()) {
      continue;
    }
    tasks.append(QVariantMap{
        {"id",      id                                },
        {"label",   data->value("label").toString()   },
        {"started", data->value("started").toInteger()},
        {"order",   data->value("order").toInteger()  }
    });
  }
  std::sort(tasks.begin(), tasks.end(), [](const QVariant& left, const QVariant& right) {
    const auto a = left.toMap();
    const auto b = right.toMap();
    const auto first = a.value("order").toLongLong();
    const auto second = b.value("order").toLongLong();
    if (first != second) {
      return first > second;
    }
    const auto start_a = a.value("started").toLongLong();
    const auto start_b = b.value("started").toLongLong();
    return start_a != start_b ? start_a > start_b
                              : a.value("id").toString() > b.value("id").toString();
  });
  return tasks;
}

yx::Result<std::optional<Plan>> Store::pending() const
{
  QLockFile lock(_directory.filePath("state.lock"));
  if (!lock.tryLock(1000)) {
    return std::unexpected(_error("job state is busy", _directory.path()));
  }
  const auto result = _pending(_directory);
  if (!result) {
    return std::unexpected(result.error());
  }
  const auto& plan = *result;
  if (plan && !plan->task.isEmpty() && !_active(_directory, plan->task)) {
    const auto cleared = _clear(_directory);
    if (!cleared) {
      return std::unexpected(cleared.error());
    }
    return std::nullopt;
  }
  return plan;
}

yx::Result<void> Store::arm(const Plan& plan) const
{
  QLockFile lock(_directory.filePath("state.lock"));
  if (!lock.tryLock(1000)) {
    return std::unexpected(_error("job state is busy", _directory.path()));
  }
  const auto current = _pending(_directory);
  if (!current) {
    return std::unexpected(current.error());
  }
  const auto& previous = *current;
  if (previous) {
    return std::unexpected(_error("cancel the existing power action first", previous->id));
  }
  if (!_valid_id(plan.id) ||
      (!plan.task.isEmpty() && (plan.deadline != 0 || !_active(_directory, plan.task))))
  {
    return std::unexpected(_error("the selected task is no longer running", plan.task));
  }
  if (plan.task.isEmpty() && plan.deadline <= QDateTime::currentSecsSinceEpoch()) {
    return std::unexpected(_error("the scheduled time has passed", {}));
  }

  return _write(_directory.filePath("plan.json"),
                {
                    {"id",       plan.id                                                            },
                    {"action",   QString::fromUtf8(model::ACTIONS.at(model::index(plan.action)).key)},
                    {"task",     plan.task                                                          },
                    {"deadline", plan.deadline                                                      },
                    {"outcome",  plan.outcome == Outcome::failure ? "failure" : "success"           }
  });
}

yx::Result<void> Store::cancel(const QString& id) const
{
  QLockFile lock(_directory.filePath("state.lock"));
  if (!lock.tryLock(1000)) {
    return std::unexpected(_error("job state is busy", _directory.path()));
  }
  const auto current = _pending(_directory);
  if (!current) {
    return std::unexpected(current.error());
  }
  const auto& previous = *current;
  if (previous && previous->id == id) {
    return _clear(_directory);
  }
  return {};
}

yx::Result<std::optional<model::Action>> Store::_complete(const QString& id,
                                                          std::optional<Outcome> result) const
{
  QLockFile lock(_directory.filePath("state.lock"));
  if (!lock.tryLock(1000)) {
    return std::unexpected(_error("job state is busy", _directory.path()));
  }
  const auto file = _directory.filePath(id + ".json");
  if (!QFile::remove(file)) {
    return std::unexpected(_error("cannot unregister task", file));
  }
  const auto saved = _pending(_directory);
  if (!saved) {
    return std::unexpected(saved.error());
  }
  const auto& plan = *saved;
  if (!plan || plan->task != id) {
    return std::nullopt;
  }
  const auto cleared = _clear(_directory);
  if (!cleared) {
    return std::unexpected(cleared.error());
  }
  return result == plan->outcome ? std::optional(plan->action) : std::nullopt;
}

yx::Result<std::optional<model::Action>> Store::fire(const QString& id) const
{
  QLockFile lock(_directory.filePath("state.lock"));
  if (!lock.tryLock(1000)) {
    return std::unexpected(_error("job state is busy", _directory.path()));
  }
  const auto result = _pending(_directory);
  if (!result) {
    return std::unexpected(result.error());
  }
  const auto& plan = *result;
  if (!plan || plan->id != id || !plan->task.isEmpty() ||
      plan->deadline > QDateTime::currentSecsSinceEpoch())
  {
    return std::nullopt;
  }
  const auto cleared = _clear(_directory);
  if (!cleared) {
    return std::unexpected(cleared.error());
  }
  return plan->action;
}

yx::Result<TaskResult> Store::run(const QStringList& command) const
{
  if (command.isEmpty()) {
    return std::unexpected(_error("missing task command", "powyx task -- command"));
  }
  const auto id = identifier();
  QLockFile lock(_directory.filePath(id + ".lock"));
  lock.setStaleLockTime(0);
  if (!lock.tryLock(0)) {
    return std::unexpected(_error("cannot register task", id));
  }
  QProcess process;
  process.setProcessChannelMode(QProcess::ForwardedChannels);
  process.setInputChannelMode(QProcess::ForwardedInputChannel);
  const auto order = std::chrono::duration_cast<std::chrono::nanoseconds>(
                         std::chrono::steady_clock::now().time_since_epoch())
                         .count();
  const auto started_at = QDateTime::currentSecsSinceEpoch();
  process.start(command.front(), command.mid(1));
  if (!process.waitForStarted()) {
    return std::unexpected(_error("cannot start task", process.errorString()));
  }
  const auto file = _directory.filePath(id + ".json");
  const auto registered = _write(file, {
                                           {"label",   command.join(' ')         },
                                           {"started", started_at                },
                                           {"order",   static_cast<qint64>(order)}
  });
  if (!registered) {
    // preserve the foreground command even if the registry cannot be written.
    process.waitForFinished(-1);
    return std::unexpected(registered.error());
  }
  const bool finished = process.state() == QProcess::NotRunning || process.waitForFinished(-1);
  std::optional<Outcome> outcome;
  if (finished) {
    outcome = process.exitStatus() == QProcess::NormalExit && process.exitCode() == 0
                  ? Outcome::success
                  : Outcome::failure;
  }
  const auto action = _complete(id, outcome);
  if (!action) {
    return std::unexpected(action.error());
  }
  const int status =
      finished && process.exitStatus() == QProcess::NormalExit ? process.exitCode() : 1;
  return TaskResult{.status = status, .action = *action};
}

} // namespace jobs
