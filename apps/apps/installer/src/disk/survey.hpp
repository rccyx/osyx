#ifndef OSYX_SURVEY_HPP
#define OSYX_SURVEY_HPP

#include "core/OsproberEntry.h"

#include <QString>
#include <QStringList>
#include <QVariantMap>

class Device;

namespace osyx {

struct Disk
{
  QString node;
  QString name;
  qint64 capacity = 0;
  QStringList systems;
  qint64 empty = 0;
  qint64 empty_start = 0;
  bool erasable = false;
  bool blank = false;
  bool bitlocker = false;
};

struct Survey
{
  Device* device;
  const OsproberEntryList& entries;
  qint64 required;
};

[[nodiscard]] Disk survey(const Survey& input);

// just app can't read the machine's disks, so its config describes some
[[nodiscard]] Disk rehearse(const QVariantMap& disk);

} // namespace osyx

#endif
