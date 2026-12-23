#include "network/monitor.hpp"

#include "network/manager.hpp"

#include <QDBusConnection>
#include <QDBusError>
#include <QDBusInterface>
#include <QVariant>
#include <chrono>
#include <expected>

namespace osyx::network {

namespace {

constexpr QLatin1StringView PROPERTIES{"org.freedesktop.DBus.Properties"};
constexpr std::chrono::milliseconds GRACE{2000};

}

Monitor::Monitor(QObject* parent)
    : QObject(parent)
{
  _grace.setSingleShot(true);
  _grace.setInterval(GRACE);
  connect(&_grace, &QTimer::timeout, this, [this] {
    _online = false;
    emit changed();
  });
}

bool Monitor::online() const
{
  return _online;
}

std::expected<void, QDBusError> Monitor::watch()
{
  QDBusConnection bus = QDBusConnection::systemBus();
  if (!_watching) {
    _watching = bus.connect(SERVICE, PATH, PROPERTIES, "PropertiesChanged", this,
                            SLOT(_properties(QString, QVariantMap)));
  }
  const QDBusError refused = bus.lastError();
  const QDBusInterface manager(SERVICE, PATH, SERVICE, bus);
  const QVariant state = manager.property("Connectivity");
  _follow(state.toUInt());
  if (!state.isValid()) {
    return std::unexpected(manager.lastError());
  }
  if (!_watching) {
    return std::unexpected(refused);
  }
  return {};
}

void Monitor::_properties(const QString& interface, const QVariantMap& properties)
{
  if (interface == SERVICE && properties.contains("Connectivity")) {
    _follow(properties.value("Connectivity").toUInt());
  }
}

void Monitor::_follow(uint state)
{
  if (state != FULL_CONNECTIVITY) {
    if (_online && !_grace.isActive()) {
      _grace.start();
    }
    return;
  }
  _grace.stop();
  if (!_online) {
    _online = true;
    emit changed();
  }
}

}
