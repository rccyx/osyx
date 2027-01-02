#include "harness/check.hpp"
#include "process/process.hpp"

#include <QCoreApplication>
#include <QProcessEnvironment>
#include <QString>
#include <QStringList>
#include <optional>
#include <ryx/ryx.hpp>

using osyx::process::ExitError;

namespace {

struct Ran
{
  std::optional<ExitError> error;
  QStringList lines;
};

Ran run(const QString& program, const QStringList& arguments)
{
  QStringList lines;
  const auto error = osyx::process::stream(
                         {.program = program,
                          .arguments = arguments,
                          .environment = QProcessEnvironment::systemEnvironment()},
                         [&lines](const QStringList& more) { lines += more; })
                         .match([] { return std::optional<ExitError>{}; },
                                ryx::on<"ProgramFailed">([](const auto& failure) {
                                  return std::optional<ExitError>{failure.cause};
                                }));
  return {.error = error, .lines = lines};
}

void a_missing_program_did_not_start()
{
  const Ran ran = run("/does/not/exist", {});
  check(ran.error && !ran.error->code && !ran.error->reason.isEmpty());
}

void a_failing_program_keeps_its_exit_code()
{
  const Ran ran = run("/bin/sh", {"-c", "exit 127"});
  check(ran.error && ran.error->code == 127);
}

void a_killed_program_has_a_reason_and_no_exit_code()
{
  const Ran ran = run("/bin/sh", {"-c", "kill -KILL $$"});
  check(ran.error && !ran.error->code && !ran.error->reason.isEmpty());
}

void errors_and_an_unfinished_last_line_are_reported()
{
  const Ran ran = run("/bin/sh", {"-c", "echo out; echo err >&2; printf last"});
  check(!ran.error);
  check((ran.lines == QStringList{"out", "err", "last"}));
}

}

int main(int argc, char** argv)
{
  const QCoreApplication app(argc, argv);
  a_missing_program_did_not_start();
  a_failing_program_keeps_its_exit_code();
  a_killed_program_has_a_reason_and_no_exit_code();
  errors_and_an_unfinished_last_line_are_reported();
}
