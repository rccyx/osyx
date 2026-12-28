#include "action/action.hpp"
#include "harness/check.hpp"
#include "integration/home.hpp"
#include "jobs/plan.hpp"
#include "jobs/store.hpp"

#include <QCoreApplication>
#include <QFile>
#include <QProcess>
#include <QString>
#include <QStringList>

namespace {
using power::jobs::Outcome;

const QStringList SUCCEEDS{"cat"};
const QStringList FAILS{"grep", "not present"};

power::jobs::Plan _after(const QString& task, Outcome outcome)
{
  return {.id = power::jobs::identifier(),
          .action = power::Action::shutdown,
          .task = task,
          .deadline = 0,
          .outcome = outcome};
}

void action_runs_once_the_task_succeeds()
{
  const Home home;
  QProcess task;
  const auto id = home.start_task(task, SUCCEEDS);
  const power::jobs::Store store(home.jobs());
  check(store.arm(_after(id, Outcome::success)).has_value());
  finish(task);
  check(task.exitCode() == 0);
  check(QFile::exists(home.marker()));
  check(store.tasks()->isEmpty());
}

void failed_task_keeps_the_machine_on()
{
  const Home home;
  QProcess task;
  const auto id = home.start_task(task, FAILS);
  const power::jobs::Store store(home.jobs());
  check(store.arm(_after(id, Outcome::success)).has_value());
  finish(task);
  check(task.exitCode() == 1);
  check(!QFile::exists(home.marker()));
}

void action_can_wait_for_a_failure()
{
  const Home home;
  QProcess task;
  const auto id = home.start_task(task, FAILS);
  const power::jobs::Store store(home.jobs());
  check(store.arm(_after(id, Outcome::failure)).has_value());
  finish(task);
  check(QFile::exists(home.marker()));
}

void cancelled_plan_leaves_the_task_alone()
{
  const Home home;
  QProcess task;
  const auto id = home.start_task(task, SUCCEEDS);
  const power::jobs::Store store(home.jobs());
  check(store.arm(_after(id, Outcome::success)).has_value());
  QProcess cancel;
  home.start(cancel, {"cancel"});
  finish(cancel);
  check(cancel.exitCode() == 0);
  check(task.state() == QProcess::Running);
  finish(task);
  check(!QFile::exists(home.marker()));
}
}

int main(int argc, char** argv)
{
  const QCoreApplication app(argc, argv);
  action_runs_once_the_task_succeeds();
  failed_task_keeps_the_machine_on();
  action_can_wait_for_a_failure();
  cancelled_plan_leaves_the_task_alone();
}
