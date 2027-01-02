#include "icons/icons.hpp"

#include "icons/names.hpp"

#include <QDir>
#include <QHash>
#include <QList>
#include <QString>
#include <Qt>

namespace osyx::icons {
namespace {

QHash<QString, QString> _files_in(const QString& path)
{
  QHash<QString, QString> files;
  for (const auto& file : QDir(path).entryList({"*.svg"}, QDir::Files)) {
    const auto name = file.chopped(4);
    files.insert(plain(name), name);
  }
  return files;
}

}

Icons::Icons(const QList<Folder>& folders)
{
  _shelves.reserve(folders.size());
  for (const auto& folder : folders) {
    _shelves.append(
        {.names = folder.names, .files = _files_in(pictures_folder(folder))});
  }
}

QString Icons::of_program(const QString& name) const
{
  const auto wanted = plain(name);
  for (const auto& shelf : _shelves) {
    if (auto icon = _file(shelf.names.programs.value(wanted)); !icon.isEmpty()) {
      return icon;
    }
    if (auto icon = shelf.files.value(wanted); !icon.isEmpty()) {
      return icon;
    }
  }
  return {};
}

QString Icons::of_site(const QString& site) const
{
  const auto address = site.toLower();
  if (auto icon = _exactly(address); !icon.isEmpty()) {
    return icon;
  }
  const auto labels = address.split('.', Qt::SkipEmptyParts);
  if (labels.size() < 2) {
    return {};
  }
  const auto& owner = labels.at(labels.size() - 2);
  if (labels.size() > 2) {
    const auto product = owner + "-" + labels.at(labels.size() - 3);
    if (auto icon = _exactly(product); !icon.isEmpty()) {
      return icon;
    }
  }
  return _exactly(owner);
}

QString Icons::_file(const QString& plain_name) const
{
  for (const auto& shelf : _shelves) {
    if (auto icon = shelf.files.value(plain_name); !icon.isEmpty()) {
      return icon;
    }
  }
  return {};
}

QString Icons::_exactly(const QString& name) const
{
  for (const auto& shelf : _shelves) {
    if (auto icon = _file(shelf.names.sites.value(name)); !icon.isEmpty()) {
      return icon;
    }
    if (auto icon = shelf.files.value(plain(name)); icon.toLower() == name) {
      return icon;
    }
  }
  return {};
}

}
