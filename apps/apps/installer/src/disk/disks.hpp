#ifndef OSYX_DISKS_HPP
#define OSYX_DISKS_HPP

#include "placement/placement.hpp"

#include <QList>
#include <QObject>
#include <QString>
#include <QVariantList>
#include <expected>

namespace Calamares {
class GlobalStorage;
}

class Config;
class Device;
class PartitionCoreModule;

namespace osyx {

struct Vanished
{
  QString path;
};

class Disks final : public QObject
{
  Q_OBJECT
  Q_PROPERTY(bool loading READ loading NOTIFY changed)
  Q_PROPERTY(QVariantList disks READ disks NOTIFY changed)
  Q_PROPERTY(int disk READ disk WRITE set_disk NOTIFY changed)
  Q_PROPERTY(QString mode READ mode WRITE set_mode NOTIFY changed)
  Q_PROPERTY(double size READ size WRITE set_size NOTIFY changed)
  Q_PROPERTY(double smallest READ smallest CONSTANT)
  Q_PROPERTY(QString key READ key CONSTANT)
  Q_PROPERTY(QString qr READ qr CONSTANT)
  Q_PROPERTY(bool placed READ placed NOTIFY changed)

private:
  Config* _config;
  PartitionCoreModule* _core;
  Placement _placement;
  QString _key;
  QString _qr;
  bool _loading = true;

public:
  Disks(Config* config, PartitionCoreModule* core);

  [[nodiscard]] bool loading() const;
  [[nodiscard]] QVariantList disks() const;
  [[nodiscard]] int disk() const;
  [[nodiscard]] QString mode() const;
  [[nodiscard]] double size() const;
  [[nodiscard]] double smallest() const;
  [[nodiscard]] const QString& key() const;
  [[nodiscard]] const QString& qr() const;
  [[nodiscard]] bool placed() const;
  [[nodiscard]] QString summary() const;

  void set_disk(int index);
  void set_mode(const QString& mode);
  void set_size(double bytes);
  void set_required(qint64 bytes);

  [[nodiscard]] Q_INVOKABLE static QString format(double bytes, int decimals = 0);

  void load();
  void rehearse(const QVariantList& disks);
  void apply();

signals:
  void changed();

private:
  void _offer(QList<Disk> disks);
  [[nodiscard]] std::expected<Device*, Vanished>
  _device(const QString& node) const;
  [[nodiscard]] static Calamares::GlobalStorage* _storage();
  void _place(Device* device, const Disk& disk);
  void _fill(Device* device, const Disk& disk);
};

}

#endif
