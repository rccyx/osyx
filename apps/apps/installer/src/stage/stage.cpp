#include "stage.hpp"

#include "CppJob.h"
#include "GlobalStorage.h"
#include "Job.h"
#include "JobQueue.h"
#include "network/network.hpp"
#include "process/process.hpp"
#include "progress.hpp"
#include "retry/pauses.hpp"
#include "utils/Logger.h"
#include "utils/PluginFactory.h"
#include "utils/System.h"
#include "utils/Variant.h"

#include <QElapsedTimer>
#include <QThread>
#include <algorithm>
#include <chrono>
#include <optional>
#include <ryx/ryx.hpp>
#include <utility>

namespace osyx {

namespace {

constexpr qsizetype TAIL = 30;
constexpr std::chrono::seconds RECHECK{5};
constexpr std::chrono::hours PATIENCE{1};

}

Stage::Stage(QObject* parent)
    : Calamares::CppJob(parent)
    , _progress(Progress::shared())
{
}

QString Stage::prettyName() const
{
  return _name;
}

QString Stage::prettyStatusMessage() const
{
  return _name;
}

void Stage::setConfigurationMap(const QVariantMap& configuration)
{
  _name = Calamares::getString(configuration, "name");
  _command = Calamares::getString(configuration, "command");
  _section.setPattern(Calamares::getString(configuration, "section"));
  _missing.setPattern(Calamares::getString(configuration, "missing"));
  if (configuration.contains("skippable")) {
    _skip_code = configuration.value("skippable").toInt();
  }
  _user = Calamares::getBool(configuration, "user", _user);
  _online = Calamares::getBool(configuration, "online", _online);
  _secrets = Calamares::getBool(configuration, "secrets", _secrets);
}

Calamares::JobResult Stage::exec()
{
  Pauses pauses;
  while (true) {
    if (auto done = _attempt(pauses)) {
      return std::move(*done);
    }
  }
}

std::optional<Calamares::JobResult> Stage::_attempt(Pauses& pauses)
{
  _left.clear();
  QStringList arguments = _argv();
  const QString program = arguments.takeFirst();
  return process::stream({.program = program,
                          .arguments = arguments,
                          .environment = _environment()},
                         [this](const QStringList& lines) { _report(lines); })
      .match(
          []() -> std::optional<Calamares::JobResult> {
            return Calamares::JobResult::ok();
          },
          ryx::on<"ProgramFailed">([this, &pauses](const auto& failure) {
            return _settle(failure.cause, pauses);
          }));
}

std::optional<Calamares::JobResult> Stage::_settle(const process::ExitError& error,
                                                   Pauses& pauses)
{
  if (!error.code) {
    _report({error.reason});
  }
  const bool skippable = _skip_code && error.code == _skip_code;
  switch (_next(skippable, pauses)) {
    case Answer::retry:
      return std::nullopt;
    case Answer::skip:
      Calamares::JobQueue::instance()->globalStorage()->insert("missing", _left);
      return Calamares::JobResult::ok();
    case Answer::stop:
      return Calamares::JobResult::error(
          tr("%1 failed.").arg(_name),
          _tail.join("\n").toHtmlEscaped().replace("\n", "<br>"));
  }
  std::unreachable();
}

Answer Stage::_next(bool skippable, Pauses& pauses)
{
  if (_online && _offline()) {
    return _reconnect() ? Answer::retry : _progress->ask(skippable);
  }
  if (_online) {
    if (const auto pause = pauses.next()) {
      _report({tr("Trying again in %1 seconds").arg(pause->count())});
      return _progress->pause(*pause, skippable);
    }
  }
  return skippable ? Answer::skip : _progress->ask(false);
}

bool Stage::_offline() const
{
  return network::online().match(
      [](bool online) { return !online; },
      ryx::on<"ConnectivityUnknown">([this](const auto& failure) {
        cWarning() << _name
                   << "NetworkManager doesn't answer:" << failure.cause.message();
        return false;
      }));
}

bool Stage::_reconnect()
{
  QElapsedTimer since;
  since.start();
  _progress->wait(true);
  while (_offline()) {
    if (since.durationElapsed() >= PATIENCE) {
      return false;
    }
    QThread::sleep(RECHECK);
  }
  _progress->wait(false);
  return true;
}

QStringList Stage::_argv() const
{
  const Calamares::GlobalStorage* storage =
      Calamares::JobQueue::instance()->globalStorage();
  const QString user = storage->value("username").toString();
  const QString command = "export PYTHONUNBUFFERED=1\n" + _command;
  QStringList argv;
  if (Calamares::System::instance()->doChroot()) {
    argv << "chroot" << storage->value("rootMountPoint").toString();
  }
  if (_user) {
    return argv << "runuser" << "-l" << user << "-c" << command;
  }
  return argv << "/bin/sh" << "-c" << command << "stage" << user;
}

QProcessEnvironment Stage::_environment() const
{
  QProcessEnvironment environment = QProcessEnvironment::systemEnvironment();
  if (!_secrets) {
    return environment;
  }
  const Calamares::GlobalStorage* storage =
      Calamares::JobQueue::instance()->globalStorage();
  for (const QVariant& partition : storage->value("partitions").toList()) {
    const QString key = partition.toMap().value("luksPassphrase").toString();
    if (!key.isEmpty()) {
      environment.insert("DISK_KEY", key);
    }
  }
  environment.insert("ENROLL_CODE", storage->value("enrollCode").toString());
  return environment;
}

void Stage::_report(const QStringList& lines)
{
  for (const QString& line : lines) {
    cDebug() << _name << line;
    _collect(line);
    _follow(line);
  }
  _tail += lines;
  _tail.remove(0, std::max<qsizetype>(0, _tail.size() - TAIL));
  if (!lines.isEmpty()) {
    _progress->push(lines);
  }
}

void Stage::_collect(const QString& line)
{
  if (_missing.pattern().isEmpty()) {
    return;
  }
  const QRegularExpressionMatch match = _missing.match(line);
  if (match.hasMatch()) {
    _left << QVariantMap{
        {"title",   match.captured(1)},
        {"command", match.captured(2)}
    };
  }
}

void Stage::_follow(const QString& line)
{
  if (_section.pattern().isEmpty()) {
    return;
  }
  const QRegularExpressionMatch match = _section.match(line);
  if (match.hasMatch()) {
    const double at = match.captured(2).toDouble();
    const double total = match.captured(3).toDouble();
    _progress->enter(tr("Setting up %1").arg(match.captured(1)));
    emit progress((at - 1) / total);
  }
}

}

CALAMARES_PLUGIN_FACTORY_DEFINITION(StageFactory, registerPlugin<osyx::Stage>();)
