#include "process/process.hpp"

#include "process/lines.hpp"

#include <QByteArray>
#include <QElapsedTimer>
#include <QProcess>
#include <QStringList>
#include <expected>

namespace osyx::process {

namespace {

constexpr int POLL_MS = 100;

void _follow(QProcess& process, const Report& report)
{
  QByteArray buffer;
  QStringList pending;
  QElapsedTimer since;
  since.start();
  const auto flush = [&] {
    if (!pending.isEmpty()) {
      report(pending);
      pending.clear();
    }
    since.restart();
  };
  while (process.state() != QProcess::NotRunning) {
    process.waitForReadyRead(POLL_MS);
    buffer += process.readAll();
    pending += take_lines(buffer);
    if (since.elapsed() >= POLL_MS) {
      flush();
    }
  }
  buffer += process.readAll() + '\n';
  pending += take_lines(buffer);
  flush();
}

}

std::expected<void, ExitError> outcome(const QProcess& process)
{
  if (process.error() == QProcess::FailedToStart) {
    return std::unexpected(ExitError{.fault = Fault::not_started,
                                     .code = 0,
                                     .reason = process.errorString()});
  }
  if (process.exitStatus() == QProcess::CrashExit) {
    return std::unexpected(ExitError{.fault = Fault::crashed,
                                     .code = 0,
                                     .reason = process.errorString()});
  }
  if (process.exitCode() != 0) {
    return std::unexpected(ExitError{.fault = Fault::refused,
                                     .code = process.exitCode(),
                                     .reason = {}});
  }
  return {};
}

std::expected<void, ExitError> stream(const Command& command, const Report& report)
{
  QProcess process;
  process.setProcessChannelMode(QProcess::MergedChannels);
  process.setStandardInputFile(QProcess::nullDevice());
  process.setWorkingDirectory("/");
  process.setProcessEnvironment(command.environment);
  process.start(command.program, command.arguments);
  if (!process.waitForStarted()) {
    return std::unexpected(ExitError{.fault = Fault::not_started,
                                     .code = 0,
                                     .reason = process.errorString()});
  }
  _follow(process, report);
  return outcome(process);
}

}
