#include "icons/names.hpp"

#include "settings/complaint.hpp"
#include "settings/table.hpp"

#include <QByteArray>
#include <QChar>
#include <QDir>
#include <QFile>
#include <QHash>
#include <QList>
#include <QString>
#include <ryx/ryx.hpp>
#include <string>
#include <utility>

namespace osyx::icons {
namespace {

bool _add(Names& names, const QString& icon, const toml::node& value)
{
  const auto* list = value.as_array();
  if (list == nullptr || !list->is_homogeneous<std::string>()) {
    return false;
  }
  for (const auto& entry : *list) {
    const auto name =
        QString::fromStdString(entry.value_or(std::string())).toLower();
    names.programs.insert(plain(name), plain(icon));
    names.sites.insert(name, plain(icon));
  }
  return true;
}

ryx::Result<Names, QString> _names_in(const toml::table& document)
{
  Names names;
  const auto* icons = document["icons"].as_table();
  if (icons == nullptr) {
    return document.empty()
               ? ryx::Result<Names, QString>(ryx::ok(std::move(names)))
               : ryx::err(QStringLiteral("everything goes under [icons]"));
  }
  for (const auto& [key, value] : *icons) {
    const auto icon = QString::fromStdString(std::string(key.str()));
    if (!_add(names, icon, value)) {
      return ryx::err(icon + " needs a list, like " + icon + " = [\"Name\"]");
    }
  }
  return ryx::ok(std::move(names));
}

auto _names_of(const Folder& folder)
{
  return ryx::run<"NamesUnreadable">(
             [path = names_file(folder)]() -> ryx::Result<QByteArray, QString> {
               if (!QFile::exists(path)) {
                 return ryx::ok(QByteArray());
               }
               return settings::read(path);
             })
      .next<"NamesInvalid">([](const QByteArray& document) {
        return settings::parse_table(document).and_then(_names_in);
      });
}

}

QString plain(const QString& name)
{
  auto plain = name.toLower();
  plain.removeIf([](QChar letter) { return !letter.isLetterOrNumber(); });
  return plain;
}

QList<Folder> folders()
{
  const auto home = QDir::home();
  return {
      {.path = home.filePath(".config/osyx/icons"),      .names = {}},
      {.path = home.filePath(".local/share/osyx/icons"), .names = {}},
      {.path = ":/icons",                                .names = {}}
  };
}

QString names_file(const Folder& folder)
{
  return QDir(folder.path).filePath("icons.toml");
}

QString pictures_folder(const Folder& folder)
{
  return QDir(folder.path).filePath("svg");
}

void read_names(QList<Folder>& folders, const Report& report)
{
  for (auto& folder : folders) {
    const auto complain = [&folder, &report](const auto& failure) {
      report({.file = names_file(folder), .reason = failure.cause});
    };
    _names_of(folder).match(
        [&folder](Names& names) { folder.names = std::move(names); },
        ryx::on<"NamesUnreadable">(complain), ryx::on<"NamesInvalid">(complain));
  }
}

}
