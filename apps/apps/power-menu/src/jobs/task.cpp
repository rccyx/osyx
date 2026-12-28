#include "jobs/task.hpp"

#include "jobs/plan.hpp"
#include "jobs/state.hpp"

#include <QDateTime>
#include <QDir>
#include <QFile>
#include <QLockFile>
#include <QProcess>
#include <QString>
#include <QStringList>
#include <QVariant>
#include <QVariantList>
#include <QtTypes>
#include <algorithm>
#include <chrono>
#include <optional>
#include <ryx/ryx.hpp>
#include <tuple>

namespace power::jobs {
namespace {

qint64 _start_order()
{
  const auto now = std::chrono::steady_clock::now().time_since_epoch();
  return std::chrono::duration_cast<std::chrono::nanoseconds>(now).count();
}

bool _newer(const QVariant& left, const QVariant& right)
{
  const auto rank = [](const QVariant& task) {
    const auto fields = task.toMap();
    return std::tuple(fields["order"].toLongLong(), fields["started"].toLongLong(),
                      fields["id"].toString());
  };
  return rank(left) > rank(right);
}

}

bool running(const QDir& directory, const QString& task)
{
  if (!valid_id(task) || !QFile::exists(directory.filePath(task + ".json"))) {
    return false;
  }
  QLockFile lock(directory.filePath(task + ".lock"));
  lock.setStaleLockTime(0);
  return !lock.tryLock(0) && lock.error() == QLockFile::LockFailedError;
}

ryx::Result<QVariantList, LoadedState::error_type>
list_tasks(const QDir& directory)
{
  QVariantList tasks;
  for (const auto& file : directory.entryList({"*.json"}, QDir::Files)) {
    const auto id = file.chopped(5);
    if (!running(directory, id)) {
      continue;
    }
    const ryx::Result saved = load_state(directory.filePath(file));
    if (!saved) {
      return ryx::err(saved.error());
    }
    if (saved->isEmpty()) {
      continue;
    }
    tasks.append(QVariantMap{
        {"id",      id                                 },
        {"label",   saved->value("label").toString()   },
        {"started", saved->value("started").toInteger()},
        {"order",   saved->value("order").toInteger()  }
    });
  }
  std::ranges::sort(tasks, _newer);
  return ryx::ok(tasks);
}

Task::Task(const QDir& directory)
    : _id(identifier())
    , _file(directory.filePath(_id + ".json"))
    , _lock(directory.filePath(_id + ".lock"))
{
  _lock.setStaleLockTime(0);
  _process.setProcessChannelMode(QProcess::ForwardedChannels);
  _process.setInputChannelMode(QProcess::ForwardedInputChannel);
}

const QString& Task::id() const
{
  return _id;
}
std::optional<Outcome> Task::outcome() const
{
  return _outcome;
}
int Task::status() const
{
  return _process.exitStatus() == QProcess::NormalExit ? _process.exitCode() : 1;
}

ryx::Result<void, QLockFile::LockError> Task::claim()
{
  if (!_lock.tryLock(0)) {
    return ryx::err(_lock.error());
  }
  return ryx::ok();
}

ryx::Result<void, QString> Task::start(const QStringList& command)
{
  _process.start(command.front(), command.mid(1));
  if (!_process.waitForStarted()) {
    return ryx::err(command.front() + ": " + _process.errorString());
  }
  return ryx::ok();
}

ryx::Result<void, QString> Task::follow(const QStringList& command)
{
  const auto listed =
      save_state(_file, {
                            {"label",   command.join(' ')                 },
                            {"started", QDateTime::currentSecsSinceEpoch()},
                            {"order",   _start_order()                    }
  });
  _wait();
  return listed;
}

ryx::Result<void, QString> Task::unlist() const
{
  QFile file(_file);
  if (!file.remove()) {
    return ryx::err(_file + ": " + file.errorString());
  }
  return ryx::ok();
}

void Task::_wait()
{
  if (_process.state() != QProcess::NotRunning && !_process.waitForFinished(-1)) {
    return;
  }
  _outcome =
      _process.exitStatus() == QProcess::NormalExit && _process.exitCode() == 0
          ? Outcome::success
          : Outcome::failure;
}

}
