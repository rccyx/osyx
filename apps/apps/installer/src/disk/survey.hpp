#ifndef OSYX_SURVEY_HPP
#define OSYX_SURVEY_HPP

#include "core/OsproberEntry.h"
#include "placement/placement.hpp"

#include <QVariantMap>

class Device;

namespace osyx {

struct Survey
{
  Device* device = nullptr;
  OsproberEntryList entries;
  qint64 required = 0;
};

[[nodiscard]] Disk survey(const Survey& input);

[[nodiscard]] Disk rehearse(const QVariantMap& disk);

}

#endif
