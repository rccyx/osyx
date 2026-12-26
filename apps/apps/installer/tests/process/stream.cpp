#include "harness/check.hpp"
#include "process/process.hpp"

#include <QCoreApplication>
#include <QProcessEnvironment>
#include <QString>
#include <QStringList>
#include <expected>

using osyx::process::ExitError;
using osyx::process::Fault;

namespace {

struct Ran
{
  std::expected<void, ExitError> outcome;
  QStringList lines;
};

Ran run(const QString& program, const QStringList& arguments)
{
  QStringList lines;
  const auto outcome = osyx::process::stream(
      {.program = program,
       .arguments = arguments,
       .environment = QProcessEnvironment::systemEnvironment()},
      [&lines](const QStringList& more) { lines += more; });
  return {.outcome = outcome, .lines = lines};
}

void a_missing_program_did_not_start()
{
  const Ran ran = run("/does/not/exist", {});
  check(!ran.outcome && ran.outcome.error().fault == Fault::not_started);
  check(!ran.outcome.error().reason.isEmpty());
}

void a_failing_program_keeps_its_exit_code()
{
  const Ran ran = run("/bin/sh", {"-c", "exit 127"});
  check(!ran.outcome && ran.outcome.error().fault == Fault::refused);
  check(ran.outcome.error().code == 127);
}

void a_killed_program_crashed()
{
  const Ran ran = run("/bin/sh", {"-c", "kill -KILL $$"});
  check(!ran.outcome && ran.outcome.error().fault == Fault::crashed);
}

void errors_and_an_unfinished_last_line_are_reported()
{
  const Ran ran = run("/bin/sh", {"-c", "echo out; echo err >&2; printf last"});
  check(ran.outcome.has_value());
  check((ran.lines == QStringList{"out", "err", "last"}));
}

}

int main(int argc, char** argv)
{
  const QCoreApplication app(argc, argv);
  a_missing_program_did_not_start();
  a_failing_program_keeps_its_exit_code();
  a_killed_program_crashed();
  errors_and_an_unfinished_last_line_are_reported();
}
