#ifndef OSYX_ICONS_NAMES_HPP
#define OSYX_ICONS_NAMES_HPP

#include "settings/complaint.hpp"

#include <QHash>
#include <QList>
#include <QString>
#include <functional>

namespace osyx::icons {

struct Names
{
  QHash<QString, QString> programs;
  QHash<QString, QString> sites;
};

struct Folder
{
  QString path;
  Names names;
};

using Report = std::function<void(const settings::Complaint&)>;

[[nodiscard]] QString plain(const QString& name);
[[nodiscard]] QList<Folder> folders();
[[nodiscard]] QString names_file(const Folder& folder);
[[nodiscard]] QString pictures_folder(const Folder& folder);
void read_names(QList<Folder>& folders, const Report& report);

}

#endif
