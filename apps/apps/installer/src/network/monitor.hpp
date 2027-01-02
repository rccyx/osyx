#ifndef OSYX_MONITOR_HPP
#define OSYX_MONITOR_HPP

#include "network/manager.hpp"

#include <QDBusConnection>
#include <QDBusError>
#include <QDBusInterface>
#include <QObject>
#include <QString>
#include <QTimer>
#include <QVariant>
#include <QVariantMap>
#include <ryx/ryx.hpp>

namespace osyx::network {

class Monitor final : public QObject
{
  Q_OBJECT

private:
  QTimer _grace;
  bool _online = false;
  bool _subscribed = false;

  void _follow(uint state);

public:
  explicit Monitor(QObject* parent = nullptr);

  [[nodiscard]] bool online() const;

  [[nodiscard]] auto subscribe()
  {
    return ryx::run<"ChangesUnheard">([this]() -> ryx::Result<void, QDBusError> {
      if (_subscribed) {
        return ryx::ok();
      }
      QDBusConnection bus = QDBusConnection::systemBus();
      _subscribed = bus.connect(SERVICE, PATH, PROPERTIES, "PropertiesChanged",
                                this, SLOT(_properties(QString, QVariantMap)));
      if (!_subscribed) {
        return ryx::err(bus.lastError());
      }
      return ryx::ok();
    });
  }

  [[nodiscard]] auto refresh()
  {
    return ryx::run<"ConnectivityUnread">(
        [this]() -> ryx::Result<void, QDBusError> {
          const QDBusInterface manager(SERVICE, PATH, SERVICE,
                                       QDBusConnection::systemBus());
          const QVariant state = manager.property("Connectivity");
          _follow(state.toUInt());
          if (!state.isValid()) {
            return ryx::err(manager.lastError());
          }
          return ryx::ok();
        });
  }

signals:
  void changed();

private slots:
  void _properties(const QString& interface, const QVariantMap& properties);
};

}

#endif
