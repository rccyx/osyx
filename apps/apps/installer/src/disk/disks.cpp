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
#include "secrets.hpp"
#include "survey.hpp"
#include "utils/String.h"

#include <QLocale>
#include <QVariantMap>
#include <algorithm>
#include <cmath>
#include <expected>
#include <kpmcore/core/device.h>
#include <kpmcore/core/partition.h>
#include <ranges>
#include <ryx/ryx.hpp>
#include <string_view>

namespace osyx {

namespace {

constexpr QLatin1StringView ERASE{"erase"};
constexpr QLatin1StringView EMPTY{"empty"};
constexpr qint64 ALIGNMENT = 1024LL * 1024;

} // namespace

Disks::Disks(Config* config, PartitionCoreModule* core)
    : _config(config)
    , _core(core)
    , _key(recovery_key())
    , _qr(qr_image(_key))
{
}

bool Disks::loading() const
{
  return _loading;
}

QVariantList Disks::disks() const
{
  QVariantList list;
  for (const Disk& disk : _disks) {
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
  return _disk;
}

QString Disks::mode() const
{
  return _mode;
}

double Disks::size() const
{
  return double(_size);
}

double Disks::smallest() const
{
  return double(_required);
}

QString Disks::key() const
{
  return _key;
}

QString Disks::qr() const
{
  return _qr;
}

bool Disks::placed() const
{
  const Disk* disk = _current();
  if (disk == nullptr) {
    return false;
  }
  if (_mode == ERASE) {
    return disk->erasable;
  }
  return _mode == EMPTY && _size >= _required && _size <= disk->empty;
}

QString Disks::summary() const
{
  const Disk* disk = _current();
  if (disk == nullptr) {
    return {};
  }
  if (disk->blank) {
    return tr("Install OSyx on all of %1, encrypted.").arg(disk->name);
  }
  if (_mode == ERASE) {
    return tr("Erase %1 and install OSyx on all of it, encrypted.")
        .arg(disk->name);
  }
  return tr("Install OSyx in %1 of empty space on %2, encrypted. Everything "
            "else on the disk stays.")
      .arg(format(double(_size)), disk->name);
}

void Disks::set_disk(int index)
{
  if (index == _disk || index < -1 || index >= _disks.size()) {
    return;
  }
  _choices.insert(_disk, {.mode = _mode, .size = _size});
  _disk = index;
  if (const auto kept = _choices.constFind(index); kept != _choices.cend()) {
    _mode = kept->mode;
    _size = kept->size;
  }
  else {
    _suggest();
  }
  emit changed();
}

void Disks::set_mode(const QString& mode)
{
  if (_current() != nullptr && mode != _mode) {
    _mode = mode;
    emit changed();
  }
}

void Disks::set_size(double bytes)
{
  const Disk* disk = _current();
  if (disk == nullptr || disk->empty == 0) {
    return;
  }
  const qint64 size = std::clamp(std::llround(bytes), _required, disk->empty);
  if (size != _size) {
    _size = size;
    emit changed();
  }
}

QString Disks::format(double bytes) const
{
  return QLocale().formattedDataSize(std::llround(bytes), 0,
                                     QLocale::DataSizeSIFormat);
}

void Disks::set_required(qint64 bytes)
{
  _required = bytes;
}
void Disks::load()
{
  _disks.clear();
  const DeviceModel* model = _core->deviceModel();
  const OsproberEntryList entries = _core->osproberEntries();
  for (int row = 0; row < model->rowCount(); ++row) {
    Device* device = model->deviceForIndex(model->index(row));
    if (device != nullptr) {
      _disks.append(
          survey({.device = device, .entries = entries, .required = _required}));
    }
  }
  _settle();
}

void Disks::rehearse(const QVariantList& disks)
{
  for (const QVariant& disk : disks) {
    _disks.append(osyx::rehearse(disk.toMap()));
  }
  _settle();
}

void Disks::_settle()
{
  _disk = _disks.size() == 1 ? 0 : -1;
  _suggest();
  _loading = false;
  emit changed();
}

void Disks::_suggest()
{
  _mode.clear();
  const Disk* disk = _current();
  if (disk == nullptr) {
    return;
  }
  if (disk->blank && disk->erasable) {
    _mode = ERASE;
  }
  else if (disk->empty > 0) {
    _mode = EMPTY;
    _size = disk->empty;
  }
}

const Disk* Disks::_current() const
{
  if (_disk < 0 || _disk >= _disks.size()) {
    return nullptr;
  }
  return &_disks.at(_disk);
}

std::expected<Device*, Vanished> Disks::_device(const QString& node) const
{
  const DeviceModel* model = _core->deviceModel();
  const auto devices = std::views::iota(0, model->rowCount()) |
                       std::views::transform([model](int row) {
                         return model->deviceForIndex(model->index(row));
                       });
  const auto found = std::ranges::find_if(devices, [&node](const Device* device) {
    return device != nullptr && device->deviceNode() == node;
  });
  if (found == devices.end()) {
    return ryx::err(Vanished{.path = node});
  }
  return *found;
}

void Disks::apply()
{
  const Disk* disk = _current();
  if (disk == nullptr || !placed()) {
    return;
  }
  if (_core->isDirty()) {
    _core->revertAllDevices();
  }
  const auto report = [](const auto& failure) {
    const std::string_view message = failure.msg();
    Calamares::ViewManager::instance()->onInstallationFailed(
        QString::fromUtf8(message.data(), qsizetype(message.size())),
        failure.cause.path);
  };
  ryx::run<"DiskVanished">([this, disk] { return _device(disk->node); })
      .msg<"The disk picked for OSyx is gone.">()
      .match(
          [this, disk](Device* device) {
            _place(device, *disk);
            _storage()->insert("luksPassphrase", Calamares::String::obscure(_key));
          },
          ryx::on<"DiskVanished">(report));
}

Calamares::GlobalStorage* Disks::_storage()
{
  return Calamares::JobQueue::instance()->globalStorage();
}

void Disks::_place(Device* device, const Disk& disk)
{
  if (_mode == EMPTY) {
    _config->setInstallChoice(Config::InstallChoice::Alongside);
    _fill(device, disk);
    return;
  }
  _config->setInstallChoice(Config::InstallChoice::Erase);
  PartitionActions::doAutopartition(
      _core, device,
      {_storage()->value("defaultPartitionTableType").toString(),
       _config->eraseFsType(), _config->luksFileSystemType(), _key,
       _storage()->value("efiSystemPartition").toString(), _required,
       _config->swapChoice()});
}

// osyx brings its own efi partition, so the other system's files stay untouched
void Disks::_fill(Device* device, const Disk& disk)
{
  const qint64 sector = device->logicalSize();
  const qint64 step = ALIGNMENT / sector;
  const qint64 first = (disk.empty_start + step - 1) / step * step;
  const qint64 last = disk.empty_start + (_size / sector) - 1;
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

} // namespace osyx
