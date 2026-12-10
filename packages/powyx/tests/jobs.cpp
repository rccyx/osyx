#include "jobs/store.hpp"

#include <QCoreApplication>
#include <QDateTime>
#include <QFile>
#include <QJsonDocument>
#include <QProcess>
#include <QProcessEnvironment>
#include <QTemporaryDir>
#include <QTest>
#include <barrier>
#include <cstdlib>
#include <future>
#include <iostream>
#include <string_view>

namespace {

void _require(bool condition, std::string_view message)
{
  if (!condition) {
    std::cerr << message << '\n';
    std::exit(EXIT_FAILURE);
  }
}

void _write(const QString& path, const QByteArray& data)
{
  QFile file(path);
  _require(file.open(QIODevice::WriteOnly), "fixture file must open");
  _require(file.write(data) == data.size(), "fixture write must succeed");
}

void _deadline()
{
  const auto now = QDateTime::currentSecsSinceEpoch();
  const auto relative = jobs::deadline(7200);
  _require(relative && *relative >= now + 7200 && *relative <= now + 7202,
           "relative duration must parse");
  _require(!jobs::deadline(0), "zero delay must fail");
  _require(!jobs::deadline(-1), "negative delay must fail");
  _require(!jobs::deadline(86400), "day-long delay must fail");
  _require(jobs::deadline(1).has_value(), "one second delay must work");
  _require(jobs::deadline(86399).has_value(), "maximum duration must work");
}

void _schedule()
{
  const QTemporaryDir directory;
  _require(directory.isValid(), "test runtime directory must exist");
  const jobs::Store store(QDir(directory.path()));
  const jobs::Plan plan{.id = jobs::identifier(),
                        .action = model::Action::shutdown,
                        .task = {},
                        .deadline = QDateTime::currentSecsSinceEpoch() + 3600};
  _require(store.arm(plan).has_value(), "schedule must arm");
  const auto armed = store.pending();
  const auto current = armed.value_or(std::nullopt);
  _require(current && current->id == plan.id, "schedule must persist");
  _require(!store.arm(plan), "duplicate plans must fail");
  const auto early = store.fire(plan.id);
  _require(early && !*early, "timer must not fire early");
  _require(store.cancel(jobs::identifier()).has_value(), "unrelated cancellation must be safe");
  const auto unchanged = store.pending();
  _require(unchanged && *unchanged, "unrelated cancellation must not remove plan");
  _require(store.cancel(plan.id).has_value(), "matching cancellation must succeed");
  const auto cancelled = store.pending();
  _require(cancelled && !*cancelled, "schedule must be removed");
  const auto fired = store.fire(plan.id);
  _require(fired && !*fired, "cancelled schedule cannot execute");
}

void _due()
{
  const QTemporaryDir directory;
  _require(directory.isValid(), "test runtime directory must exist");
  const jobs::Store store(QDir(directory.path()));
  const auto id = jobs::identifier();
  _write(directory.filePath("plan.json"),
         QJsonDocument(QJsonObject{
                           {"id",       id                                    },
                           {"action",   "reboot"                              },
                           {"task",     ""                                    },
                           {"deadline", QDateTime::currentSecsSinceEpoch() - 1}
  })
             .toJson(QJsonDocument::Compact));
  const auto unrelated = store.fire(jobs::identifier());
  _require(unrelated && !*unrelated, "only matching timer can claim plan");
  const auto due = store.fire(id);
  _require(due && *due == model::Action::reboot, "due schedule must claim action");
  const auto repeated = store.fire(id);
  _require(repeated && !*repeated, "timer may claim action only once");
}

class TaskFixture
{
private:
  QTemporaryDir _directory;
  QDir _runtime{_directory.path() + "/powyx-jobs"};
  jobs::Store _store{_runtime};
  QString _marker{_directory.filePath("executed")};
  QProcess _process;

public:
  TaskFixture()
  {
    _require(_directory.isValid(), "test runtime directory must exist");
    _require(QDir().mkpath(_runtime.path()), "job directory must exist");
    _require(QDir().mkpath(_directory.filePath("osyx/powyx")), "config directory must exist");
    const auto cmd = ("/usr/bin/touch " + _marker).toUtf8();
    _write(_directory.filePath("osyx/powyx/config.toml"),
           "[actions]\nlock = \"" + cmd + "\"\nsuspend = \"" + cmd + "\"\nreboot = \"" + cmd +
               "\"\nshutdown = \"" + cmd + "\"\n");
    _write(_directory.filePath("osyx/powyx/theme.toml"), "[theme]\nconfirm = \"#E7BE5B\"\n");
    auto env = QProcessEnvironment::systemEnvironment();
    env.insert("XDG_RUNTIME_DIR", _directory.path());
    env.insert("XDG_CONFIG_HOME", _directory.path());
    _process.setProcessEnvironment(env);
  }

  void start(const QString& binary, const QStringList& command)
  {
    QStringList args{"task", "--"};
    args.append(command);
    _process.start(binary, args);
    _require(_process.waitForStarted(), "task supervisor must start");
    _require(QTest::qWaitFor(
                 [this] {
                   const auto tasks = _store.tasks();
                   return tasks && tasks->size() == 1;
                 },
                 3000),
             "running task must become visible");
  }

  [[nodiscard]] QString arm(jobs::Outcome outcome = jobs::Outcome::success) const
  {
    const auto tasks = _store.tasks();
    _require(tasks && tasks->size() == 1, "registered task must exist");
    const auto task = tasks->front().toMap().value("id").toString();
    const auto id = jobs::identifier();
    _require(_store
                 .arm({.id = id,
                       .action = model::Action::shutdown,
                       .task = task,
                       .deadline = 0,
                       .outcome = outcome})
                 .has_value(),
             "task must arm");
    const auto pending = _store.pending();
    const auto current = pending.value_or(std::nullopt);
    _require(current && current->outcome == outcome, "outcome must persist");
    return id;
  }

  void verify_exclusivity() const
  {
    const auto tasks = _store.tasks();
    _require(tasks && tasks->size() == 1, "registered task must exist");
    const jobs::Plan scheduled{.id = jobs::identifier(),
                               .action = model::Action::shutdown,
                               .task = {},
                               .deadline = QDateTime::currentSecsSinceEpoch() + 3600};
    const jobs::Plan after_task{.id = jobs::identifier(),
                                .action = model::Action::lock,
                                .task = tasks->front().toMap().value("id").toString(),
                                .deadline = 0,
                                .outcome = jobs::Outcome::failure};
    const jobs::Store reopened(_runtime);
    _require(_store.arm(scheduled).has_value(), "schedule must arm first");
    _require(!reopened.arm(after_task), "schedule must reject an after-task plan");
    const auto schedule = reopened.pending().value_or(std::nullopt);
    _require(schedule && schedule->id == scheduled.id, "schedule must survive conflicting arm");
    cancel(scheduled.id);
    _require(reopened.arm(after_task).has_value(), "after-task plan must arm after cancellation");
    _require(!_store.arm(scheduled), "after-task plan must reject a schedule");
    const auto task = _store.pending().value_or(std::nullopt);
    _require(task && task->id == after_task.id && task->outcome == jobs::Outcome::failure,
             "task plan must survive conflicting arm");
    cancel(after_task.id);

    // Race independent store instances for the same pending slot.
    std::barrier gate(2);
    auto schedule_attempt = std::async(std::launch::async, [&] {
      gate.arrive_and_wait();
      return _store.arm(scheduled);
    });
    auto task_attempt = std::async(std::launch::async, [&] {
      gate.arrive_and_wait();
      return reopened.arm(after_task);
    });
    const auto schedule_won = schedule_attempt.get().has_value();
    const auto task_won = task_attempt.get().has_value();
    _require(schedule_won != task_won, "exactly one simultaneous plan must arm");
    const auto winner_id = schedule_won ? scheduled.id : after_task.id;
    const auto winner = reopened.pending().value_or(std::nullopt);
    _require(winner && winner->id == winner_id, "the winning plan must be the sole persisted plan");
    cancel(winner_id);
    const auto cleared = _store.pending();
    _require(cleared && !*cleared, "cancelling the winner must free the pending slot");
  }

  void finish()
  {
    _process.closeWriteChannel();
    _require(_process.waitForFinished(5000), "task supervisor must finish");
    _require(_process.exitStatus() == QProcess::NormalExit, "task supervisor must exit normally");
    const auto pending = _store.pending();
    _require(pending && !*pending, "completed task must consume plan");
    const auto tasks = _store.tasks();
    _require(tasks && tasks->isEmpty(), "completed task must unregister");
  }
  [[nodiscard]] int status() const
  {
    return _process.exitCode();
  }

  [[nodiscard]] bool executed() const
  {
    return QFile::exists(_marker);
  }

  void cancel(const QString& id) const
  {
    _require(_store.cancel(id).has_value(), "cancel task plan must succeed");
  }
};

void _success(const QString& binary)
{
  TaskFixture fixture;
  fixture.start(binary, {"/usr/bin/cat"});
  const auto id = fixture.arm();
  _require(!id.isEmpty(), "armed task must have id");
  fixture.finish();
  _require(fixture.status() == 0, "successful task/action must succeed");
  _require(fixture.executed(), "successful task must execute configured action");
}

void _failure(const QString& binary)
{
  TaskFixture fixture;
  fixture.start(binary, {"/usr/bin/grep", "not present"});
  const auto id = fixture.arm();
  _require(!id.isEmpty(), "armed task must have id");
  fixture.finish();
  _require(fixture.status() == 1, "failed task status must propagate");
  _require(!fixture.executed(), "failed task must not execute power action");
}

void _on_fail(const QString& binary, bool fails)
{
  TaskFixture fixture;
  if (fails) {
    fixture.start(binary, {"/usr/bin/grep", "not present"});
  }
  else {
    fixture.start(binary, {"/usr/bin/cat"});
  }
  const auto id = fixture.arm(jobs::Outcome::failure);
  _require(!id.isEmpty(), "failure plan must arm");
  fixture.finish();
  _require(fixture.status() == 0, "task or configured action must succeed");
  _require(fixture.executed() == fails, "failure plan must execute only on failure");
}

void _cancel(const QString& binary)
{
  TaskFixture fixture;
  fixture.start(binary, {"/usr/bin/cat"});
  const auto id = fixture.arm();
  fixture.cancel(id);
  fixture.finish();
  _require(fixture.status() == 0, "task must continue after cancel");
  _require(!fixture.executed(), "cancelled plan must not execute");
}

void _exclusive(const QString& binary)
{
  TaskFixture fixture;
  fixture.start(binary, {"/usr/bin/cat"});
  fixture.verify_exclusivity();
  fixture.finish();
  _require(fixture.status() == 0, "registered command must continue normally");
  _require(!fixture.executed(), "cancelled competing plans must not execute");
}

} // namespace

int main(int argc, char** argv)
{
  QCoreApplication application(argc, argv);
  const auto args = QCoreApplication::arguments();
  _require(args.size() == 3, "expected powyx path and test name");
  const auto& name = args.at(2);
  if (name == "deadline") {
    _deadline();
  }
  else if (name == "schedule") {
    _schedule();
  }
  else if (name == "due") {
    _due();
  }
  else if (name == "task_success") {
    _success(args.at(1));
  }
  else if (name == "task_failure") {
    _failure(args.at(1));
  }
  else if (name == "on_fail_matches") {
    _on_fail(args.at(1), true);
  }
  else if (name == "on_fail_skips_success") {
    _on_fail(args.at(1), false);
  }
  else if (name == "exclusive_plans") {
    _exclusive(args.at(1));
  }
  else if (name == "task_cancel") {
    _cancel(args.at(1));
  }
  else {
    return EXIT_FAILURE;
  }
  return EXIT_SUCCESS;
}
