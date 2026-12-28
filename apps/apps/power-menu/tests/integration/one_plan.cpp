#include "action/action.hpp"
#include "harness/check.hpp"
#include "integration/home.hpp"
#include "jobs/plan.hpp"
#include "jobs/store.hpp"

#include <QCoreApplication>
#include <QDateTime>
#include <QProcess>
#include <QString>
#include <barrier>
#include <thread>

namespace {
using power::jobs::Plan;
using power::jobs::Store;

Plan _scheduled()
{
  return {.id = power::jobs::identifier(),
          .action = power::Action::shutdown,
          .task = {},
          .deadline = QDateTime::currentSecsSinceEpoch() + 3600};
}

Plan _after(const QString& task)
{
  return {.id = power::jobs::identifier(),
          .action = power::Action::lock,
          .task = task,
          .deadline = 0};
}

void schedule_and_task_block_each_other()
{
  const Home home;
  QProcess process;
  const auto task = home.start_task(process, {"cat"});
  const Store store(home.jobs());
  const auto scheduled = _scheduled();
  check(store.arm(scheduled).has_value());
  check(!store.arm(_after(task)));
  check(store.cancel(scheduled.id).has_value());
  check(store.arm(_after(task)).has_value());
  check(!store.arm(_scheduled()));
  finish(process);
}

void only_one_wins_at_the_same_moment()
{
  const Home home;
  const auto directory = home.jobs();
  std::barrier gate(2);
  bool first = false;
  bool second = false;
  const auto race = [&](bool& armed) {
    const Store store(directory);
    const auto plan = _scheduled();
    gate.arrive_and_wait();
    armed = store.arm(plan).has_value();
  };
  {
    const std::jthread left([&] { race(first); });
    const std::jthread right([&] { race(second); });
  }
  check(first != second);
}
}

int main(int argc, char** argv)
{
  const QCoreApplication app(argc, argv);
  schedule_and_task_block_each_other();
  only_one_wins_at_the_same_moment();
}
