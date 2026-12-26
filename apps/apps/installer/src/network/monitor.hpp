#ifndef OSYX_MONITOR_HPP
#define OSYX_MONITOR_HPP

#include <QDBusError>
#include <QObject>
#include <QString>
#include <QTimer>
#include <QVariantMap>
#include <expected>

namespace osyx::network {

class Monitor final : public QObject
{
  Q_OBJECT

private:
  QTimer _grace;
  bool _online = false;
  bool _watching = false;

public:
  explicit Monitor(QObject* parent = nullptr);

  [[nodiscard]] bool online() const;
  [[nodiscard]] std::expected<void, QDBusError> watch();

signals:
  void changed();

private slots:
  void _properties(const QString& interface, const QVariantMap& properties);

private:
  void _follow(uint state);
};

}

#endif
