#include "network/monitor.hpp"

#include "network/manager.hpp"

#include <QVariant>
#include <chrono>

namespace osyx::network {

namespace {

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
