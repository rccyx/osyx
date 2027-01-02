#ifndef OSYX_WIFI_HPP
#define OSYX_WIFI_HPP

#include "network/network.hpp"
#include "work.hpp"

#include <QList>
#include <QObject>
#include <QString>
#include <QVariantList>
#include <ryx/ryx.hpp>

namespace osyx {

class Wifi final : public QObject
{
  Q_OBJECT
  Q_PROPERTY(bool online READ online NOTIFY online_changed)
  Q_PROPERTY(bool scanning READ scanning NOTIFY scanning_changed)
  Q_PROPERTY(bool joining READ joining NOTIFY joining_changed)
  Q_PROPERTY(QVariantList networks READ networks NOTIFY networks_changed)
  Q_PROPERTY(QString error READ error NOTIFY error_changed)
  Q_PROPERTY(bool passed READ passed NOTIFY passed_changed)

private:
  network::Monitor _monitor;
  QList<network::Network> _networks;
  QString _error;
  QString _ssid;
  bool _scanning = false;
  bool _stale = false;
  bool _joining = false;
  bool _passed = false;
  Work _scan;
  Work _join;

public:
  explicit Wifi(QObject* parent);

  [[nodiscard]] bool online() const;
  [[nodiscard]] bool scanning() const;
  [[nodiscard]] bool joining() const;
  [[nodiscard]] QVariantList networks() const;
  [[nodiscard]] const QString& error() const;
  [[nodiscard]] bool passed() const;

  void watch();
  void pass();
  Q_INVOKABLE void scan();
  Q_INVOKABLE void clear();
  Q_INVOKABLE void join(const QString& ssid, const QString& password);
  Q_INVOKABLE void cancel();

signals:
  void online_changed();
  void scanning_changed();
  void joining_changed();
  void networks_changed();
  void error_changed();
  void passed_changed();

private:
  void _list(network::Rescan rescan);
  [[nodiscard]] ryx::task<void> _load(network::Rescan rescan);
  [[nodiscard]] ryx::task<void> _refresh(network::Rescan rescan);
  [[nodiscard]] ryx::task<void> _connect(network::Login login);
  [[nodiscard]] ryx::task<void> _abandon();
  [[nodiscard]] ryx::task<void> _forget();
  void _set_joining(bool joining);
  void _fail(const QString& error);
};

}

#endif
