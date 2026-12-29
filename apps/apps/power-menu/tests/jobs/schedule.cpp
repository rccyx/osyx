#include "action/action.hpp"
#include "harness/check.hpp"
#include "harness/file.hpp"
#include "jobs/plan.hpp"
#include "jobs/store.hpp"

#include <QByteArray>
#include <QDateTime>
#include <QDir>
#include <QTemporaryDir>
#include <optional>

namespace {
using power::Action;
using power::jobs::Plan;
using power::jobs::Store;

Plan _in_an_hour()
{
  return {.id = power::jobs::identifier(),
          .action = Action::hibernate,
          .task = {},
          .deadline = QDateTime::currentSecsSinceEpoch() + 3600};
}

void schedule_waits_for_its_time()
{
  const QTemporaryDir directory;
  const Store store(QDir(directory.path()));
  const auto plan = _in_an_hour();
  check(store.arm(plan).has_value());
  const auto pending = store.pending();
  check(pending && *pending && (*pending)->id == plan.id);
  check((*pending)->action == Action::hibernate);
  const auto fired = store.fire(plan.id);
  check(fired && !*fired);
}

void second_schedule_is_refused()
{
  const QTemporaryDir directory;
  const Store store(QDir(directory.path()));
  check(store.arm(_in_an_hour()).has_value());
  check(!store.arm(_in_an_hour()));
}

void only_its_own_id_cancels_a_schedule()
{
  const QTemporaryDir directory;
  const Store store(QDir(directory.path()));
  const auto plan = _in_an_hour();
  check(store.arm(plan).has_value());
  check(store.cancel(power::jobs::identifier()).has_value());
  check(store.pending().value_or(std::nullopt).has_value());
  check(store.cancel(plan.id).has_value());
  check(!store.pending().value_or(plan));
}

void due_schedule_fires_once()
{
  const QTemporaryDir directory;
  const Store store(QDir(directory.path()));
  const auto id = power::jobs::identifier();
  const auto past = QByteArray::number(QDateTime::currentSecsSinceEpoch() - 1);
  write_file(
      directory.filePath("plan.json"),
      R"({"id":")" + id.toUtf8() +
          R"(","action":"reboot","task":"","outcome":"success","deadline":)" +
          past + "}");
  check(!store.fire(power::jobs::identifier()).value_or(Action::lock));
  const auto due = store.fire(id);
  check(due && *due == Action::reboot);
  check(!store.fire(id).value_or(Action::lock));
}

void broken_plan_is_an_error()
{
  const QTemporaryDir directory;
  const Store store(QDir(directory.path()));
  write_file(directory.filePath("plan.json"), R"({"id":"x","action":"explode"})");
  check(!store.pending());
}
}

int main()
{
  schedule_waits_for_its_time();
  second_schedule_is_refused();
  only_its_own_id_cancels_a_schedule();
  due_schedule_fires_once();
  broken_plan_is_an_error();
}
