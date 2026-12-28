#ifndef POWER_JOBS_TASK_HPP
#define POWER_JOBS_TASK_HPP

#include "jobs/plan.hpp"
#include "jobs/state.hpp"

#include <QDir>
#include <QLockFile>
#include <QProcess>
#include <QString>
#include <QStringList>
#include <QVariantList>
#include <optional>
#include <ryx/ryx.hpp>

namespace power::jobs {

using LoadedState = decltype(ryx::Result(load_state(QString{})));

[[nodiscard]] bool running(const QDir& directory, const QString& task);
[[nodiscard]] ryx::Result<QVariantList, LoadedState::error_type>
list_tasks(const QDir& directory);

class Task final
{
private:
  QString _id;
  QString _file;
  QLockFile _lock;
  QProcess _process;
  std::optional<Outcome> _outcome;

public:
  explicit Task(const QDir& directory);

  [[nodiscard]] const QString& id() const;
  [[nodiscard]] std::optional<Outcome> outcome() const;
  [[nodiscard]] int status() const;

  [[nodiscard]] ryx::Result<void, QLockFile::LockError> claim();
  [[nodiscard]] ryx::Result<void, QString> start(const QStringList& command);
  [[nodiscard]] ryx::Result<void, QString> follow(const QStringList& command);
  [[nodiscard]] ryx::Result<void, QString> unlist() const;

private:
  void _wait();
};

}

#endif
