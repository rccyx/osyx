#include "disks.hpp"

#include "Config.h"
#include "GlobalStorage.h"
#include "JobQueue.h"
#include "ViewManager.h"
#include "core/DeviceModel.h"
#include "core/KPMHelpers.h"
#include "core/OsproberEntry.h"
#include "core/PartUtils.h"
#include "core/PartitionActions.h"
#include "core/PartitionCoreModule.h"
#include "core/PartitionInfo.h"
#include "placement/placement.hpp"
#include "qr.hpp"
#include "secrets.hpp"
#include "survey.hpp"
#include "utils/Logger.h"
#include "utils/String.h"

#include <QList>
#include <QLocale>
#include <QVariantMap>
#include <algorithm>
#include <cmath>
#include <kpmcore/core/device.h>
#include <kpmcore/core/partition.h>
#include <ryx/ryx.hpp>
#include <system_error>
#include <utility>

namespace osyx {

namespace {

struct Vanished
{
  QString path;
};

constexpr QLatin1StringView ERASE{"erase"};
constexpr QLatin1StringView EMPTY{"empty"};
constexpr qint64 ALIGNMENT = 1024LL * 1024;

QString _name(Mode mode)
{
  switch (mode) {
    case Mode::none:
      return {};
    case Mode::erase:
      return ERASE;
    case Mode::empty:
      return EMPTY;
  }
  std::unreachable();
}

Mode _mode(const QString& name)
{
  if (name == ERASE) {
    return Mode::erase;
  }
  return name == EMPTY ? Mode::empty : Mode::none;
}

QList<Device*> _devices(const PartitionCoreModule& core)
{
  QList<Device*> devices;
  const DeviceModel* model = core.deviceModel();
  for (int row = 0; row < model->rowCount(); ++row) {
    if (Device* device = model->deviceForIndex(model->index(row))) {
      devices << device;
    }
  }
  return devices;
}

auto _device(const PartitionCoreModule& core, const QString& node)
{
  return ryx::run<"DiskVanished">(
             [&core, node]() -> ryx::Result<Device*, Vanished> {
               const QList<Device*> devices = _devices(core);
               const auto found =
                   std::ranges::find(devices, node, &Device::deviceNode);
               if (found == devices.end()) {
                 return ryx::err(Vanished{.path = node});
               }
               return ryx::ok(*found);
             })
      .msg<"The disk picked for OSyx is gone.">();
}

}

Disks::Disks(Config* config, PartitionCoreModule* core)
    : _config(config)
    , _core(core)
    , _key(recovery_key())
{
}

bool Disks::loading() const
{
  return _loading;
}

QVariantList Disks::disks() const
{
  QVariantList list;
  for (const Disk& disk : _placement.disks()) {
    list << QVariantMap{
        {"name",      disk.name            },
        {"node",      disk.node            },
        {"capacity",  double(disk.capacity)},
        {"systems",   disk.systems         },
        {"empty",     double(disk.empty)   },
        {"erasable",  disk.erasable        },
        {"blank",     disk.blank           },
        {"bitlocker", disk.bitlocker       },
    };
  }
  return list;
}

int Disks::disk() const
{
  return _placement.index();
}

QString Disks::mode() const
{
  return _name(_placement.mode());
}

double Disks::size() const
{
  return double(_placement.size());
}

double Disks::smallest() const
{
  return double(_placement.required());
}

const QString& Disks::key() const
{
  return _key;
}

QString Disks::qr(const QColor& ink) const
{
  return qr_image(_key, ink).match(
      [](const QString& image) { return image; },
      ryx::on<"QrNotEncoded">([](const auto& failure) {
        cWarning() << "disk: cannot draw the recovery key:"
                   << std::make_error_code(failure.cause).message();
        return QString();
      }));
}

bool Disks::placed() const
{
  return _placement.ready();
}

QString Disks::summary() const
{
  const Disk* disk = _placement.disk();
  if (disk == nullptr) {
    return {};
  }
  if (disk->blank) {
    return tr("Install OSyx on all of %1, encrypted.").arg(disk->name);
  }
  if (_placement.mode() == Mode::erase) {
    return tr("Erase %1 and install OSyx on all of it, encrypted.")
        .arg(disk->name);
  }
  return tr("Install OSyx in %1 of empty space on %2, encrypted. Everything "
            "else on the disk stays.")
      .arg(format(double(_placement.size()), 1), disk->name);
}

void Disks::set_disk(int index)
{
  if (_placement.pick(index)) {
    emit changed();
  }
}

void Disks::set_mode(const QString& mode)
{
  if (_placement.choose(_mode(mode))) {
    emit changed();
  }
}

void Disks::set_size(double bytes)
{
  if (_placement.resize(std::llround(bytes))) {
    emit changed();
  }
}

QString Disks::format(double bytes, int decimals)
{
  return QLocale().formattedDataSize(std::llround(bytes), decimals,
                                     QLocale::DataSizeSIFormat);
}

void Disks::set_required(qint64 bytes)
{
  _placement.require(bytes);
}

void Disks::load()
{
  QList<Disk> disks;
  const OsproberEntryList entries = _core->osproberEntries();
  for (Device* device : _devices(*_core)) {
    disks.append(survey({.device = device,
                         .entries = entries,
                         .required = _placement.required()}));
  }
  _offer(std::move(disks));
}

void Disks::rehearse(const QVariantList& disks)
{
  QList<Disk> described;
  for (const QVariant& disk : disks) {
    described.append(osyx::rehearse(disk.toMap()));
  }
  _offer(std::move(described));
}

void Disks::_offer(QList<Disk> disks)
{
  _placement.offer(std::move(disks));
  _loading = false;
  emit changed();
}

void Disks::apply()
{
  const Disk* disk = _placement.disk();
  if (disk == nullptr || !placed()) {
    return;
  }
  if (_core->isDirty()) {
    _core->revertAllDevices();
  }
  _device(*_core, disk->node)
      .match(
          [this, disk](Device* device) {
            _place(device, *disk);
            _storage()->insert("luksPassphrase", Calamares::String::obscure(_key));
          },
          ryx::on<"DiskVanished">([](const auto& failure) {
            Calamares::ViewManager::instance()->onInstallationFailed(
                QString::fromUtf8(failure.msg()), failure.cause.path);
          }));
}

Calamares::GlobalStorage* Disks::_storage()
{
  return Calamares::JobQueue::instance()->globalStorage();
}

void Disks::_place(Device* device, const Disk& disk)
{
  if (_placement.mode() == Mode::empty) {
    _config->setInstallChoice(Config::InstallChoice::Alongside);
    _fill(device, disk);
    return;
  }
  _config->setInstallChoice(Config::InstallChoice::Erase);
  PartitionActions::doAutopartition(
      _core, device,
      {_storage()->value("defaultPartitionTableType").toString(),
       _config->eraseFsType(), _config->luksFileSystemType(), _key,
       _storage()->value("efiSystemPartition").toString(), _placement.required(),
       _config->swapChoice()});
}

void Disks::_fill(Device* device, const Disk& disk)
{
  const qint64 sector = device->logicalSize();
  const qint64 step = ALIGNMENT / sector;
  const qint64 first = (disk.empty_start + step - 1) / step * step;
  const qint64 last = disk.empty_start + (_placement.size() / sector) - 1;
  const qint64 root = first + (PartUtils::efiFilesystemRecommendedSize() / sector);
  Partition* esp = KPMHelpers::createNewPartition(
      device->partitionTable(), *device, PartitionRole(PartitionRole::Primary),
      FileSystem::Fat32, QString(), first, root - 1, PartitionTable::Flags());
  PartitionInfo::setFormat(esp, true);
  PartitionInfo::setMountPoint(esp,
                               _storage()->value("efiSystemPartition").toString());
  _core->createPartition(device, esp, KPM_PARTITION_FLAG_ESP);
  _core->layoutApply(device, root, last, _config->luksFileSystemType(), _key);
}

}
