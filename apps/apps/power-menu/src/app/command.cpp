#include "app/command.hpp"

#include "action/action.hpp"
#include "app/perform.hpp"
#include "app/runtime.hpp"
#include "diagnostic.hpp"
#include "jobs/plan.hpp"
#include "jobs/schedule.hpp"
#include "jobs/store.hpp"

#include <QDebug>
#include <QDir>
#include <QString>
#include <QStringList>
#include <QtLogging>
#include <optional>
#include <ryx/ryx.hpp>
#include <sysexits.h>

namespace power {
namespace {

using diagnostic::exits_with;

int _cancel()
{
  QDir directory;
  return open_runtime()
      .next<"LookupFailed">([&directory](const QDir& runtime) {
        directory = runtime;
        return jobs::Store(runtime).pending();
      })
      .msg<"can't find the pending action">()
      .next<"CancelFailed">([&](const std::optional<jobs::Plan>& plan) {
        const jobs::Store store(directory);
        using Cancelled = decltype(jobs::disarm(store, *plan));
        return plan ? jobs::disarm(store, *plan) : Cancelled(ryx::ok());
      })
      .msg<"can't cancel the pending action">()
      .match([] { return EX_OK; },
             ryx::on<"RuntimeUnavailable">(exits_with(EX_UNAVAILABLE)),
             ryx::on<"LookupFailed">(exits_with(EX_IOERR)),
             ryx::on<"CancelFailed">(exits_with(EX_IOERR)));
}

int _fire(const QString& id)
{
  return open_runtime()
      .next<"FireFailed">(
          [&id](const QDir& runtime) { return jobs::Store(runtime).fire(id); })
      .msg<"can't run the scheduled action">()
      .match(
          [](const std::optional<Action>& action) {
            return action ? perform(*action) : EX_OK;
          },
          ryx::on<"RuntimeUnavailable">(exits_with(EX_UNAVAILABLE)),
          ryx::on<"FireFailed">(exits_with(EX_IOERR)));
}

int _run_task(const QStringList& command)
{
  return open_runtime()
      .next<"TaskFailed">([&command](const QDir& runtime) {
        return jobs::Store(runtime).run(command);
      })
      .msg<"can't follow the task">()
      .match(
          [](const jobs::TaskEnd& end) {
            return end.action ? perform(*end.action) : end.status;
          },
          ryx::on<"RuntimeUnavailable">(exits_with(EX_UNAVAILABLE)),
          ryx::on<"TaskFailed">(exits_with(EX_IOERR)));
}

}

int run_command(const QStringList& arguments)
{
  const auto& name = arguments.front();
  if (name == "cancel" && arguments.size() == 1) {
    return _cancel();
  }
  if (name == "--fire" && arguments.size() == 2) {
    return _fire(arguments.at(1));
  }
  if (name == "task" && arguments.size() > 2 && arguments.at(1) == "--") {
    return _run_task(arguments.mid(2));
  }
  qCritical(
      "usage: power-menu | power-menu task -- command [args...] | "
      "power-menu cancel");
  return EX_USAGE;
}

}
