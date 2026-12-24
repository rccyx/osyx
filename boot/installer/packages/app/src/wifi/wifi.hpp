#ifndef OSYX_WIFI_HPP
#define OSYX_WIFI_HPP

#include <QObject>
#include <QPointer>
#include <QProcess>
#include <QString>
#include <QStringList>
#include <QVariantList>
#include <QVariantMap>
#include <functional>
#include <optional>
#include <ryx/ryx.hpp>

class QTimer;

namespace osyx {

class Wifi final : public QObject
{
  Q_OBJECT
  Q_PROPERTY(bool online READ online NOTIFY online_changed)
  Q_PROPERTY(bool scanning READ scanning NOTIFY scanning_changed)
  Q_PROPERTY(bool joining READ joining NOTIFY joining_changed)
  Q_PROPERTY(QVariantList networks READ networks NOTIFY networks_changed)
  Q_PROPERTY(QString error READ error NOTIFY error_changed)

  using Outcome = ryx::Result<QString, QString>;
  using Done = std::function<void(const Outcome&)>;

  QVariantList _networks;
  QString _error;
  QString _ssid;
  QString _failure;
  QTimer* _offline;
  QPointer<QProcess> _process;
  bool _online = false;
  bool _watching = false;
  bool _scanning = false;
  bool _stale = false;
  bool _joining = false;
  bool _cancelled = false;

public:
  explicit Wifi(QObject* parent);

  [[nodiscard]] bool online() const;
  [[nodiscard]] bool scanning() const;
  [[nodiscard]] bool joining() const;
  [[nodiscard]] QVariantList networks() const;
  [[nodiscard]] QString error() const;

  void watch();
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

private slots:
  void _properties(const QString& interface, const QVariantMap& properties);
  void _connectivity(uint state);
  void _list(const char* rescan);
  void _listed(const Outcome& outcome);
  void _add(const QStringList& profile);
  void _joined(const Outcome& outcome);
  [[nodiscard]] std::optional<QString> _security(const QString& ssid) const;
  void _fail(const QString& error);
  QProcess* _run(const QStringList& arguments, const Done& done);
};

} // namespace osyx

#endif
