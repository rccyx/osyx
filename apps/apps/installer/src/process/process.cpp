#include "process/process.hpp"

#include "process/lines.hpp"

#include <QByteArray>
#include <QElapsedTimer>
#include <QProcess>
#include <QStringList>
#include <optional>
#include <ryx/ryx.hpp>

namespace osyx::process {

namespace {

constexpr int POLL_MS = 100;

}

ryx::Result<void, ExitError> outcome(const QProcess& process)
{
  if (process.error() == QProcess::FailedToStart ||
      process.exitStatus() == QProcess::CrashExit)
  {
    return ryx::err(
        ExitError{.code = std::nullopt, .reason = process.errorString()});
  }
  if (process.exitCode() != 0) {
    return ryx::err(ExitError{.code = process.exitCode(), .reason = {}});
  }
  return ryx::ok();
}

void follow(QProcess& process, const Report& report)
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
