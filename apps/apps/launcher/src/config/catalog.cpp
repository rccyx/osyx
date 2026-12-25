#include "config/config.hpp"
#include "config/document.hpp"
#include "config/table.hpp"
#include "icons.hpp"

#include <QFileInfo>
#include <QRegularExpression>
#include <QString>
#include <QStringList>
#include <QUrl>
#include <QVector>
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

bool _valid_string(const QString& value)
{
  return !value.trimmed().isEmpty() && !value.contains(QChar::Null);
}

struct Fields
{
  std::initializer_list<std::string_view> required;
  std::initializer_list<std::string_view> optional;
};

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
  if (!_valid_string(args.front())) {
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
    if (!value || !_valid_string(QString::fromStdString(*value))) {
      return ryx::err(error);
    }
    names.push_back(QString::fromStdString(*value));
  }
  return ryx::ok(std::move(names));
}

ryx::Result<QStringList, QString> _web_arguments(const toml::table& table)
{
  const auto browser = text(table["browser"]);
  const auto profile = text(table["profile"]);
  const auto url = text(table["url"]);
  static const QStringList hosts{"google-chrome",
                                 "google-chrome-stable",
                                 "google-chrome-beta",
                                 "google-chrome-unstable",
                                 "chromium",
                                 "chromium-browser",
                                 "brave-browser",
                                 "brave-browser-stable",
                                 "brave"};
  if (!_valid_string(browser) || browser.endsWith(QChar('/')) ||
      (browser.contains(QChar('/')) && !browser.startsWith(QChar('/'))) ||
      !hosts.contains(QFileInfo(browser).fileName()))
  {
    return ryx::err(QStringLiteral("unsupported web browser executable"));
  }
  static const QRegularExpression controls(QStringLiteral(R"([\x00-\x1f\x7f])"));
  if (!_valid_string(profile) || profile != profile.trimmed() || profile == "." ||
      profile == ".." || profile.contains(QChar('/')) ||
      profile.contains(QChar('\\')) || controls.match(profile).hasMatch())
  {
    return ryx::err(QStringLiteral("profile must be a browser directory name"));
  }
  static const QRegularExpression http(
      QStringLiteral(R"(\Ahttps?://[^/?#\s]+(?:[/?#]\S*)?\z)"),
      QRegularExpression::CaseInsensitiveOption |
          QRegularExpression::UseUnicodePropertiesOption);
  if (!_valid_string(url) || controls.match(url).hasMatch() ||
      !http.match(url).hasMatch())
  {
    return ryx::err(QStringLiteral("url must be an HTTP(S) URL"));
  }
  const QUrl address(url, QUrl::StrictMode);
  if (!address.isValid() || address.host().isEmpty()) {
    return ryx::err(QStringLiteral("url must contain a valid host and port"));
  }
  return ryx::ok(
      QStringList{browser, "--profile-directory=" + profile, "--app=" + url});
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
  if (!_valid_string(app.name) || !valid_icon(app.icon)) {
    return ryx::err(QStringLiteral("invalid name or icon basename"));
  }
  const auto type =
      table.contains("type") ? text(table["type"]) : QString("native");
  return _app_fields(table, type)
      .and_then([&] { return _aliases(table); })
      .and_then([&](QStringList&& aliases) {
        app.aliases = std::move(aliases);
        return type == "web" ? _web_arguments(table)
                             : _arguments(table["command"]);
      })
      .transform([&](QStringList&& command) {
        app.command = std::move(command);
        return std::move(app);
      });
}

ryx::Result<QVector<App>, QString> _entries(const toml::table& doc,
                                            const QString& path)
{
  const auto* apps = doc["apps"].as_array();
  if (doc.size() != 1 || apps == nullptr) {
    return ryx::err(path + ": expected only [[apps]] entries (or apps = [])");
  }
  QVector<App> entries;
  entries.reserve(static_cast<qsizetype>(apps->size()));
  for (const auto& node : *apps) {
    const auto* table = node.as_table();
    const auto where =
        path + ": apps[" + QString::number(entries.size() + 1) + "]";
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

ryx::Result<QVector<App>, QString> parse_catalog(const Document& document)
{
  return parse_table(document).and_then(
      [&](const toml::table& doc) { return _entries(doc, document.path); });
}

}
