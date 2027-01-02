#ifndef OSYX_PROCESS_HPP
#define OSYX_PROCESS_HPP

#include <QProcess>
#include <QProcessEnvironment>
#include <QString>
#include <QStringList>
#include <functional>
#include <optional>
#include <ryx/ryx.hpp>
#include <utility>

namespace osyx::process {

struct ExitError
{
  std::optional<int> code;
  QString reason;
};

struct Command
{
  QString program;
  QStringList arguments;
  QProcessEnvironment environment;
};

using Report = std::function<void(const QStringList&)>;

[[nodiscard]] ryx::Result<void, ExitError> outcome(const QProcess& process);

void follow(QProcess& process, const Report& report);

[[nodiscard]] inline auto stream(Command command, Report report)
{
  return ryx::run<"ProgramFailed">(
      [command = std::move(command),
       report = std::move(report)]() -> ryx::Result<void, ExitError> {
        QProcess process;
        process.setProcessChannelMode(QProcess::MergedChannels);
        process.setStandardInputFile(QProcess::nullDevice());
        process.setWorkingDirectory("/");
        process.setProcessEnvironment(command.environment);
        process.start(command.program, command.arguments);
        if (!process.waitForStarted()) {
          return ryx::err(
              ExitError{.code = std::nullopt, .reason = process.errorString()});
        }
        follow(process, report);
        return outcome(process);
      });
}

}

#endif
