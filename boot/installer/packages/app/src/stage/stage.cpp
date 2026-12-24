#include "stage.hpp"

#include "CppJob.h"
#include "GlobalStorage.h"
#include "Job.h"
#include "JobQueue.h"
#include "progress.hpp"
#include "utils/Logger.h"
#include "utils/PluginFactory.h"
#include "utils/System.h"
#include "utils/Variant.h"

#include <QDBusConnection>
#include <QDBusInterface>
#include <QDBusReply>
#include <QElapsedTimer>
#include <QThread>
#include <algorithm>
#include <array>
#include <chrono>
#include <cstddef>

namespace osyx {

namespace {

constexpr QLatin1StringView NETWORK{"org.freedesktop.NetworkManager"};
constexpr QLatin1StringView NETWORK_PATH{"/org/freedesktop/NetworkManager"};
constexpr uint FULL = 4;
constexpr int NOT_STARTED = 127;
constexpr int POLL_MS = 100;
constexpr qsizetype TAIL = 30;
constexpr std::chrono::seconds RECHECK{5};
constexpr std::chrono::hours PATIENCE{1};
// how long to wait before each new try
constexpr std::array<std::chrono::seconds, 2> PAUSES{std::chrono::seconds{15},
                                                     std::chrono::seconds{30}};

bool _connected()
{
  QDBusInterface manager(NETWORK, NETWORK_PATH, NETWORK,
                         QDBusConnection::systemBus());
  const QDBusReply<uint> state = manager.call("CheckConnectivity");
  return !state.isValid() || state.value() == FULL;
}

// a counter redraws its line with carriage returns, only the last one counts
QString _text(const QByteArray& raw)
{
  static const QRegularExpression escapes(
      QStringLiteral("\x1b(\\[[0-9;?]*[A-Za-z]|\\][^\x07]*\x07|[()].)"));
  const QString text = QString::fromUtf8(raw).remove(escapes).trimmed();
  return text.section('\r', -1).trimmed();
}

QStringList _lines(QByteArray& buffer)
{
  const qsizetype end = buffer.lastIndexOf('\n');
  if (end < 0) {
    return {};
  }
  QStringList lines;
  for (const QByteArray& raw : buffer.first(end).split('\n')) {
    const QString line = _text(raw);
    if (!line.isEmpty()) {
      lines << line;
    }
  }
  buffer.remove(0, end + 1);
  return lines;
}

} // namespace

Stage::Stage(QObject* parent)
    : Calamares::CppJob(parent), _progress(Progress::shared())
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
  _skippable =
      int(Calamares::getInteger(configuration, "skippable", _skippable));
  _user = Calamares::getBool(configuration, "user", _user);
  _online = Calamares::getBool(configuration, "online", _online);
  _secrets = Calamares::getBool(configuration, "secrets", _secrets);
}

Calamares::JobResult Stage::exec()
{
  std::size_t retried = 0;
  while (true) {
    const int code = _run();
    if (code == 0) {
      return Calamares::JobResult::ok();
    }
    switch (_next(_skippable != 0 && code == _skippable, retried)) {
    case Answer::retry:
      break;
    case Answer::skip:
      Calamares::JobQueue::instance()->globalStorage()->insert("missing",
                                                               _left);
      return Calamares::JobResult::ok();
    case Answer::stop:
      return Calamares::JobResult::error(
          tr("%1 failed.").arg(_name),
          _tail.join("\n").toHtmlEscaped().replace("\n", "<br>"));
    }
  }
}

// what to do about a failed run. only the apps are ever left out
Answer Stage::_next(bool apps, std::size_t& retried)
{
  if (_online && !_connected()) {
    return _reconnect() ? Answer::retry : _progress->ask(apps);
  }
  if (_online && retried < PAUSES.size()) {
    const std::chrono::seconds pause = PAUSES.at(retried++);
    _report({tr("Trying again in %1 seconds").arg(pause.count())});
    return _progress->pause(pause, apps);
  }
  retried = 0;
  return apps ? Answer::skip : _progress->ask(false);
}

// false when it's been gone for too long, the screen stays offline then
bool Stage::_reconnect()
{
  QElapsedTimer since;
  since.start();
  _progress->wait(true);
  while (!_connected()) {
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
  // python holds its output back when nobody's at the terminal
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

// only root can read a root process' environment, arguments are open to all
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

int Stage::_run()
{
  _left.clear();
  QStringList argv = _argv();
  QProcess process;
  process.setProcessChannelMode(QProcess::MergedChannels);
  process.setStandardInputFile(QProcess::nullDevice());
  process.setWorkingDirectory("/");
  process.setProcessEnvironment(_environment());
  process.start(argv.takeFirst(), argv);
  if (!process.waitForStarted()) {
    _report({process.errorString()});
    return NOT_STARTED;
  }
  _stream(process);
  return process.exitStatus() == QProcess::NormalExit ? process.exitCode()
                                                      : NOT_STARTED;
}

void Stage::_stream(QProcess& process)
{
  QByteArray buffer;
  QStringList pending;
  QElapsedTimer since;
  since.start();
  while (process.state() != QProcess::NotRunning) {
    process.waitForReadyRead(POLL_MS);
    buffer += process.readAll();
    pending += _lines(buffer);
    // a compiler prints faster than anyone reads
    if (since.elapsed() >= POLL_MS) {
      _report(pending);
      pending.clear();
      since.restart();
    }
  }
  buffer += process.readAll() + '\n';
  _report(pending + _lines(buffer));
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

// what the last screen lists as left out
void Stage::_collect(const QString& line)
{
  if (_missing.pattern().isEmpty()) {
    return;
  }
  const QRegularExpressionMatch match = _missing.match(line);
  if (match.hasMatch()) {
    _left << QVariantMap{{"title", match.captured(1)},
                         {"command", match.captured(2)}};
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
    _progress->enter(tr("Installing %1 (%2 of %3)")
                         .arg(match.captured(1))
                         .arg(at)
                         .arg(total));
    emit progress((at - 1) / total);
  }
}

} // namespace osyx

CALAMARES_PLUGIN_FACTORY_DEFINITION(StageFactory,
                                    registerPlugin<osyx::Stage>();)
