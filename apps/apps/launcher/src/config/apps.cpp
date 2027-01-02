#include "config/config.hpp"
#include "config/web.hpp"
#include "settings/table.hpp"

#include <QByteArray>
#include <QRegularExpression>
#include <QString>
#include <QStringList>
#include <QVector>
#include <Qt>
#include <QtCore/qcontainerfwd.h>
#include <QtTypes>
#include <algorithm>
#include <initializer_list>
#include <ryx/result.hpp>
#include <string>
#include <string_view>
#include <utility>

namespace launcher::config {
namespace {

using osyx::settings::text;

struct Fields
{
  std::initializer_list<std::string_view> required;
  std::initializer_list<std::string_view> optional;
};

bool _valid_icon(const QString& name)
{
  static const QRegularExpression pattern(
      QStringLiteral(R"(\A[A-Za-z0-9_-][A-Za-z0-9_.-]*\z)"));
  return pattern.match(name).hasMatch() &&
         !name.endsWith(QStringLiteral(".svg"), Qt::CaseInsensitive) &&
         !name.endsWith(QStringLiteral(".png"), Qt::CaseInsensitive);
}

bool _has_keys(const toml::table& table, const Fields& fields)
{
  for (const auto key : fields.required) {
    if (!table.contains(key)) {
      return false;
    }
  }
  for (const auto& [key, value] : table) {
    static_cast<void>(value);
    const auto name = key.str();
    if (std::ranges::find(fields.required, name) == fields.required.end() &&
        std::ranges::find(fields.optional, name) == fields.optional.end())
    {
      return false;
    }
  }
  return true;
}

ryx::Result<QStringList, QString>
_arguments(const toml::node_view<const toml::node>& node)
{
  const auto* array = node.as_array();
  if (array == nullptr || array->empty()) {
    return ryx::err(QStringLiteral("expected a nonempty command array"));
  }
  QStringList args;
  for (const auto& arg : *array) {
    const auto value = arg.value<std::string>();
    if (!value || value->find('\0') != std::string::npos) {
      return ryx::err(
          QStringLiteral("command arguments must be strings without NUL"));
    }
    args.push_back(QString::fromStdString(*value));
  }
  if (!filled(args.front())) {
    return ryx::err(QStringLiteral("executable must not be empty"));
  }
  return ryx::ok(std::move(args));
}

ryx::Result<QStringList, QString> _aliases(const toml::table& table)
{
  if (!table.contains("aliases")) {
    return ryx::ok(QStringList{});
  }
  const auto* aliases = table["aliases"].as_array();
  const auto error =
      QStringLiteral("aliases must be an array of nonempty strings");
  if (aliases == nullptr) {
    return ryx::err(error);
  }
  QStringList names;
  for (const auto& alias : *aliases) {
    const auto value = alias.value<std::string>();
    if (!value || !filled(QString::fromStdString(*value))) {
      return ryx::err(error);
    }
    names.push_back(QString::fromStdString(*value));
  }
  return ryx::ok(std::move(names));
}

ryx::Result<void, QString> _app_fields(const toml::table& table,
                                       const QString& type)
{
  if (type == "native") {
    if (!_has_keys(table,
                   {
                       .required = {"name", "icon", "command"},
                       .optional = {"type", "aliases"}
    }))
    {
      return ryx::err(QStringLiteral("invalid native application fields"));
    }
  }
  else if (type == "web") {
    if (!_has_keys(
            table,
            {
                .required = {"name", "icon", "type", "browser", "profile", "url"},
                .optional = {"aliases"}
    }))
    {
      return ryx::err(QStringLiteral("invalid web application fields"));
    }
  }
  else {
    return ryx::err(QStringLiteral("type must be native or web"));
  }
  return ryx::ok();
}

ryx::Result<App, QString> _application(const toml::table& table)
{
  App app{.name = text(table["name"]),
          .icon = text(table["icon"]),
          .command = {},
          .aliases = {}};
  if (!filled(app.name) || !_valid_icon(app.icon)) {
    return ryx::err(QStringLiteral("invalid name or icon basename"));
  }
  const auto type =
      table.contains("type") ? text(table["type"]) : QString("native");
  return _app_fields(table, type)
      .and_then([&] { return _aliases(table); })
      .and_then([&](QStringList&& aliases) {
        app.aliases = std::move(aliases);
        return type == "web" ? web_command(table) : _arguments(table["command"]);
      })
      .transform([&](QStringList&& command) {
        app.command = std::move(command);
        return std::move(app);
      });
}

ryx::Result<QVector<App>, QString> _entries(const toml::table& doc)
{
  const auto* apps = doc["apps"].as_array();
  if (doc.size() != 1 || apps == nullptr) {
    return ryx::err(
        QStringLiteral("expected only [[apps]] entries (or apps = [])"));
  }
  QVector<App> entries;
  entries.reserve(static_cast<qsizetype>(apps->size()));
  for (const auto& node : *apps) {
    const auto* table = node.as_table();
    const auto where = "apps[" + QString::number(entries.size() + 1) + "]";
    if (table == nullptr) {
      return ryx::err(where + ": expected an application table");
    }
    auto app = _application(*table);
    if (!app) {
      return ryx::err(where + ": " + app.error());
    }
    entries.push_back(std::move(*app));
  }
  return ryx::ok(std::move(entries));
}

}

ryx::Result<QVector<App>, QString> parse_apps(const QByteArray& document)
{
  return osyx::settings::parse_table(document).and_then(_entries);
}

}
