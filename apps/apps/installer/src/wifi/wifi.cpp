#include "wifi.hpp"

#include "utils/Logger.h"

#include <QDBusConnection>
#include <QDBusInterface>
#include <QProcess>
#include <QTimer>
#include <algorithm>
#include <chrono>
#include <optional>
#include <utility>

namespace osyx {

namespace {

enum class Lock
{
  open,
  psk,
  sae,
  unsupported
};

constexpr QLatin1StringView SERVICE{"org.freedesktop.NetworkManager"};
constexpr QLatin1StringView PATH{"/org/freedesktop/NetworkManager"};
constexpr QLatin1StringView PROPERTIES{"org.freedesktop.DBus.Properties"};
constexpr QLatin1StringView WAIT{"30"};
constexpr uint FULL = 4;
constexpr qsizetype FIELDS = 4;
constexpr std::chrono::milliseconds GRACE{2000};

Lock _lock(const QString& security)
{
  if (security.isEmpty() || security == "--") {
    return Lock::open;
  }
  if (security.contains("802.1X") || security.contains("WEP") ||
      security.contains("OWE"))
  {
    return Lock::unsupported;
  }
  if (security.contains("WPA1") || security.contains("WPA2")) {
    return Lock::psk;
  }
  if (security.contains("WPA3")) {
    return Lock::sae;
  }
  return Lock::unsupported;
}

template <typename T> bool _update(T& field, T value)
{
  if (field == value) {
    return false;
  }
  field = std::move(value);
  return true;
}

QStringList _split(const QString& line)
{
  QStringList fields{QString()};
  bool escaped = false;
  for (const QChar c : line) {
    if (!escaped && c == '\\') {
      escaped = true;
      continue;
    }
    if (!escaped && c == ':') {
      fields.append(QString());
      continue;
    }
    fields.last().append(c);
    escaped = false;
  }
  return fields;
}

QVariantMap _network(const QStringList& fields)
{
  return {
      {"active",   fields.at(0) == "*"                            },
      {"ssid",     fields.at(1)                                   },
      {"signal",   fields.at(2).toInt()                           },
      {"secure",   !fields.at(3).isEmpty() && fields.at(3) != "--"},
      {"security", fields.at(3)                                   },
  };
}

QVariantList _parse(const QString& output)
{
  QVariantList networks;
  QStringList seen;
  for (const QString& line : output.split('\n', Qt::SkipEmptyParts)) {
    const QStringList fields = _split(line);
    if (fields.size() < FIELDS || fields.at(1).isEmpty() ||
        seen.contains(fields.at(1)))
    {
      continue;
    }
    seen << fields.at(1);
    networks << _network(fields);
  }
  std::ranges::stable_sort(networks, [](const QVariant& a, const QVariant& b) {
    return a.toMap().value("signal").toInt() > b.toMap().value("signal").toInt();
  });
  return networks;
}

} // namespace

Wifi::Wifi(QObject* parent)
    : QObject(parent)
    , _offline(new QTimer(this))
{
  _offline->setSingleShot(true);
  _offline->setInterval(GRACE);
  connect(_offline, &QTimer::timeout, this, [this] {
    _online = false;
    emit online_changed();
  });
}

bool Wifi::online() const
{
  return _online;
}

bool Wifi::scanning() const
{
  return _scanning;
}

bool Wifi::joining() const
{
  return _joining;
}

QVariantList Wifi::networks() const
{
  return _networks;
}

QString Wifi::error() const
{
  return _error;
}

void Wifi::watch()
{
  QDBusConnection bus = QDBusConnection::systemBus();
  if (!_watching) {
    _watching = bus.connect(SERVICE, PATH, PROPERTIES, "PropertiesChanged", this,
                            SLOT(_properties(QString, QVariantMap)));
  }
  const QDBusInterface manager(SERVICE, PATH, SERVICE, bus);
  _connectivity(manager.property("Connectivity").toUInt());
  _list("auto");
}

void Wifi::scan()
{
  clear();
  _list("yes");
}

void Wifi::clear()
{
  if (_update(_error, QString())) {
    emit error_changed();
  }
}

void Wifi::join(const QString& ssid, const QString& password)
{
  if (_joining) {
    return;
  }
  clear();
  const std::optional<QString> security = _security(ssid);
  if (!security) {
    _fail(tr("%1 is out of range. Look again.").arg(ssid));
    return;
  }
  const Lock lock = _lock(*security);
  if (lock == Lock::unsupported) {
    _fail(tr("%1 needs a kind of sign-in OSyx can't do yet. Pick another "
             "network.")
              .arg(ssid));
    return;
  }
  _joining = true;
  emit joining_changed();
  _ssid = ssid;
  _failure = tr("Couldn't connect to %1.").arg(ssid);
  QStringList profile{"connection", "add", "type", "wifi",
                      "con-name",   ssid,  "ssid", ssid};
  if (lock != Lock::open) {
    profile << "wifi-sec.key-mgmt" << (lock == Lock::sae ? "sae" : "wpa-psk")
            << "wifi-sec.psk" << password;
    _failure =
        tr("Couldn't connect to %1. Check the password and try again.").arg(ssid);
  }
  _process = _run({"connection", "delete", "id", ssid},
                  [this, profile](const Outcome& deleted) {
                    if (_cancelled) {
                      _joined(deleted);
                      return;
                    }
                    _add(profile);
                  });
}

void Wifi::cancel()
{
  if (!_joining) {
    return;
  }
  _cancelled = true;
  if (_process != nullptr) {
    _process->kill();
  }
}

void Wifi::_properties(const QString& interface, const QVariantMap& properties)
{
  if (interface == SERVICE && properties.contains("Connectivity")) {
    _connectivity(properties.value("Connectivity").toUInt());
  }
}

void Wifi::_connectivity(uint state)
{
  if (state != FULL) {
    if (_online && !_offline->isActive()) {
      _offline->start();
    }
    return;
  }
  _offline->stop();
  if (_update(_online, true)) {
    emit online_changed();
  }
}

void Wifi::_list(const char* rescan)
{
  if (_scanning) {
    _stale = true;
    return;
  }
  _scanning = true;
  emit scanning_changed();
  _run({"-t", "-e", "yes", "-f", "IN-USE,SSID,SIGNAL,SECURITY", "device", "wifi",
        "list", "--rescan", rescan},
       [this](const Outcome& outcome) { _listed(outcome); });
}

void Wifi::_listed(const Outcome& outcome)
{
  _scanning = false;
  emit scanning_changed();
  if (!outcome) {
    cWarning() << "wifi: cannot list networks:" << outcome.error();
    _fail(tr("Couldn't look for networks. Try again."));
  }
  else if (_update(_networks, _parse(*outcome))) {
    emit networks_changed();
  }
  if (std::exchange(_stale, false)) {
    _list("no");
  }
}

void Wifi::_add(const QStringList& profile)
{
  _process = _run(profile, [this](const Outcome& added) {
    if (!added || _cancelled) {
      _joined(added);
      return;
    }
    _process = _run({"-w", WAIT, "connection", "up", "id", _ssid},
                    [this](const Outcome& up) { _joined(up); });
  });
}

void Wifi::_joined(const Outcome& outcome)
{
  _joining = false;
  emit joining_changed();
  const bool cancelled = std::exchange(_cancelled, false);
  if (cancelled || !outcome) {
    if (!cancelled) {
      cWarning() << "wifi:" << _failure << outcome.error();
      _fail(_failure);
    }
    _run({"connection", "delete", "id", _ssid}, [](const Outcome&) {});
  }
  _list("no");
}

std::optional<QString> Wifi::_security(const QString& ssid) const
{
  for (const QVariant& network : _networks) {
    const QVariantMap fields = network.toMap();
    if (fields.value("ssid").toString() == ssid) {
      return fields.value("security").toString();
    }
  }
  return std::nullopt;
}

void Wifi::_fail(const QString& error)
{
  if (_update(_error, error)) {
    emit error_changed();
  }
}

QProcess* Wifi::_run(const QStringList& arguments, const Done& done)
{
  auto* process = new QProcess(this);
  process->setProcessChannelMode(QProcess::MergedChannels);
  connect(process, &QProcess::finished, this,
          [process, done](int code, QProcess::ExitStatus status) {
            const QString output = QString::fromUtf8(process->readAll()).trimmed();
            process->deleteLater();
            if (status == QProcess::NormalExit && code == 0) {
              done(ryx::ok(output));
              return;
            }
            done(ryx::err(output));
          });
  connect(process, &QProcess::errorOccurred, this,
          [process, done](QProcess::ProcessError error) {
            if (error != QProcess::FailedToStart) {
              return;
            }
            process->deleteLater();
            done(ryx::err(process->errorString()));
          });
  process->start("nmcli", arguments);
  return process;
}

} // namespace osyx
