#include "harness/check.hpp"
#include "harness/file.hpp"
#include "jobs/plan.hpp"
#include "jobs/store.hpp"
#include "menu/menu.hpp"
#include "window/overlay.hpp"

#include <QByteArray>
#include <QDir>
#include <QGuiApplication>
#include <QLockFile>
#include <QString>
#include <QTemporaryDir>
#include <QTest>

namespace {
void without_a_task_nothing_can_be_armed()
{
  Overlay overlay;
  overlay.open("After a task");
  check(overlay.menu().deferred()->mode() == "task");
  check(overlay.find("text", "No running tasks") != nullptr);
  overlay.click(overlay.word("shutdown"));
  overlay.click(overlay.word("shutdown"));
  check(!overlay.menu().selected() && !overlay.menu().deferred()->has_plan());
  check(overlay.menu().deferred()->message() == "Select a running task");
}

void newest_task_is_picked_until_you_choose()
{
  const QTemporaryDir directory;
  const auto older = power::jobs::identifier();
  const auto newer = power::jobs::identifier();
  QLockFile older_lock(directory.filePath(older + ".lock"));
  QLockFile newer_lock(directory.filePath(newer + ".lock"));
  check(older_lock.tryLock(0) && newer_lock.tryLock(0));
  write_file(directory.filePath(older + ".json"),
             R"({"label":"make","started":100,"order":1})");
  write_file(directory.filePath(newer + ".json"),
             R"({"label":"rsync","started":200,"order":2})");

  power::Menu menu({.can_hibernate = true,
                    .store = power::jobs::Store(QDir(directory.path()))});
  menu.deferred()->setMode("task");
  check(menu.deferred()->task() == newer && menu.deferred()->task_index() == 0);
  menu.deferred()->stepTask(1);
  check(menu.deferred()->task() == older);
  menu.deferred()->stepTask(1);
  check(menu.deferred()->task() == newer);
  menu.deferred()->selectTask(older);
  menu.deferred()->setOutcome("failure");
  check(menu.deferred()->task() == older && menu.deferred()->task_index() == 1);
  check(menu.deferred()->outcome() == "failure");

  menu.activate("shutdown");
  check(menu.pending_action() == "shutdown");
  older_lock.unlock();
  check(QTest::qWaitFor(
      [&menu, &newer] { return menu.deferred()->task() == newer; }));
  check(menu.pending_action().isEmpty());
}

void running_time_reads_like_a_clock()
{
  check(power::Deferred::elapsed(100, 854) == "12m 34s");
  check(power::Deferred::elapsed(100, 7300) == "2h 0m 0s");
  check(power::Deferred::elapsed(0, 50) == "0m 0s");
}
}

int main(int argc, char** argv)
{
  const QGuiApplication app(argc, argv);
  without_a_task_nothing_can_be_armed();
  newest_task_is_picked_until_you_choose();
  running_time_reads_like_a_clock();
}
