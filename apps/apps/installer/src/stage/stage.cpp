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
#include <expected>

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
  _skippable = int(Calamares::getInteger(configuration, "skippable", _skippable));
  _user = Calamares::getBool(configuration, "user", _user);
  _online = Calamares::getBool(configuration, "online", _online);
  _secrets = Calamares::getBool(configuration, "secrets", _secrets);
}

Calamares::JobResult Stage::exec()
{
  Pauses pauses;
  while (true) {
    const auto ran = _run();
    if (ran) {
      return Calamares::JobResult::ok();
    }
    const bool apps = _skippable != 0 && ran.error().code == _skippable;
    switch (_next(apps, pauses)) {
      case Answer::retry:
        break;
      case Answer::skip:
        Calamares::JobQueue::instance()->globalStorage()->insert("missing", _left);
        return Calamares::JobResult::ok();
      case Answer::stop:
        return Calamares::JobResult::error(
            tr("%1 failed.").arg(_name),
            _tail.join("\n").toHtmlEscaped().replace("\n", "<br>"));
    }
  }
}

Answer Stage::_next(bool apps, Pauses& pauses)
{
  if (_online && _offline()) {
    return _reconnect() ? Answer::retry : _progress->ask(apps);
  }
  if (_online) {
    if (const auto pause = pauses.next()) {
      _report({tr("Trying again in %1 seconds").arg(pause->count())});
      return _progress->pause(*pause, apps);
    }
  }
  return apps ? Answer::skip : _progress->ask(false);
}

bool Stage::_offline() const
{
  const auto online = network::online();
  if (!online) {
    cWarning() << _name
               << "NetworkManager doesn't answer:" << online.error().message();
    return false;
  }
  return !*online;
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

std::expected<void, process::ExitError> Stage::_run()
{
  _left.clear();
  QStringList argv = _argv();
  const QString program = argv.takeFirst();
  const auto ran = process::stream(
      {.program = program, .arguments = argv, .environment = _environment()},
      [this](const QStringList& lines) { _report(lines); });
  if (!ran && ran.error().fault != process::Fault::refused) {
    _report({ran.error().reason});
  }
  return ran;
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
