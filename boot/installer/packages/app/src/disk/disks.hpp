#ifndef OSYX_DISKS_HPP
#define OSYX_DISKS_HPP

#include "survey.hpp"

#include <QHash>
#include <QObject>
#include <QString>
#include <QStringList>
#include <QVariantList>
#include <QVector>
#include <expected>

namespace Calamares {
class GlobalStorage;
}

class Config;
class PartitionCoreModule;

namespace osyx {

struct Vanished
{
  QString path;
};

struct Choice
{
  QString mode;
  qint64 size = 0;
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
  QVector<Disk> _disks;
  QHash<int, Choice> _choices;
  QString _mode;
  QString _key;
  QString _qr;
  qint64 _required = 0;
  qint64 _size = 0;
  int _disk = -1;
  bool _loading = true;

public:
  Disks(Config* config, PartitionCoreModule* core);

  [[nodiscard]] bool loading() const;
  [[nodiscard]] QVariantList disks() const;
  [[nodiscard]] int disk() const;
  [[nodiscard]] QString mode() const;
  [[nodiscard]] double size() const;
  [[nodiscard]] double smallest() const;
  [[nodiscard]] QString key() const;
  [[nodiscard]] QString qr() const;
  [[nodiscard]] bool placed() const;
  [[nodiscard]] QString summary() const;

  void set_disk(int index);
  void set_mode(const QString& mode);
  void set_size(double bytes);
  void set_required(qint64 bytes);

  [[nodiscard]] Q_INVOKABLE QString format(double bytes) const;

  void load();
  void rehearse(const QVariantList& disks);
  void apply();

signals:
  void changed();

private:
  void _settle();
  void _suggest();
  [[nodiscard]] const Disk* _current() const;
  [[nodiscard]] std::expected<Device*, Vanished>
  _device(const QString& node) const;
  [[nodiscard]] static Calamares::GlobalStorage* _storage();
  void _place(Device* device, const Disk& disk);
  void _fill(Device* device, const Disk& disk);
};

} // namespace osyx

#endif
