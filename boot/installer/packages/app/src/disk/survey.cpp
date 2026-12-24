#include "survey.hpp"

#include "core/OsproberEntry.h"
#include "partition/PartitionIterator.h"

#include <cmath>
#include <kpmcore/core/device.h>
#include <kpmcore/core/partition.h>
#include <kpmcore/core/partitionrole.h>
#include <kpmcore/core/partitiontable.h>
#include <kpmcore/fs/filesystem.h>

using Calamares::Partition::PartitionIterator;

namespace osyx {

namespace {

constexpr double GIGABYTE = 1e9;
constexpr QLatin1StringView WINDOWS{"Windows"};

QStringList _systems(const Device* device, const OsproberEntryList& entries)
{
  QStringList systems;
  for (const OsproberEntry& entry : entries) {
    if (entry.path.startsWith(device->deviceNode()) &&
        !entry.prettyName.isEmpty())
    {
      // os-prober calls most of them Windows Boot Manager
      systems << (entry.prettyName.contains(WINDOWS) ? QString(WINDOWS)
                                                     : entry.prettyName);
    }
  }
  systems.removeDuplicates();
  return systems;
}

Disk _scan(Device* device, qint64 required)
{
  Disk disk{
      .node = device->deviceNode(),
      .name = device->name().isEmpty() ? device->deviceNode() : device->name(),
      .capacity = device->capacity(),
      .systems = {},
      .empty = 0,
      .empty_start = 0,
      .erasable = false,
      .blank = true,
      .bitlocker = false,
  };
  bool mounted = false;
  for (auto it = PartitionIterator::begin(device);
       it != PartitionIterator::end(device); ++it)
  {
    const Partition* partition = *it;
    if (!partition->roles().has(PartitionRole::Unallocated)) {
      disk.blank = false;
      mounted = mounted || partition->isMounted();
      disk.bitlocker = disk.bitlocker ||
                       partition->fileSystem().type() == FileSystem::BitLocker;
    }
    else if (partition->capacity() > disk.empty) {
      disk.empty = partition->capacity();
      disk.empty_start = partition->firstSector();
    }
  }
  const PartitionTable* table = device->partitionTable();
  // an old mbr table can run out of partition slots
  if (mounted || disk.empty < required || table == nullptr ||
      table->type() != PartitionTable::gpt)
  {
    disk.empty = 0;
  }
  disk.erasable = !mounted && disk.capacity >= required;
  return disk;
}

} // namespace

Disk survey(const Survey& input)
{
  Disk disk = _scan(input.device, input.required);
  disk.systems = _systems(input.device, input.entries);
  // a locked windows can hide from os-prober
  if (disk.bitlocker && !disk.systems.contains(WINDOWS)) {
    disk.systems.prepend(WINDOWS);
  }
  return disk;
}

Disk rehearse(const QVariantMap& disk)
{
  const auto bytes = [&disk](const QString& key) {
    return std::llround(disk.value(key).toDouble() * GIGABYTE);
  };
  return {
      .node = disk.value("node").toString(),
      .name = disk.value("name").toString(),
      .capacity = bytes("capacity"),
      .systems = disk.value("systems").toStringList(),
      .empty = bytes("empty"),
      .empty_start = 0,
      .erasable = disk.value("erasable").toBool(),
      .blank = disk.value("blank").toBool(),
      .bitlocker = disk.value("bitlocker").toBool(),
  };
}

} // namespace osyx
