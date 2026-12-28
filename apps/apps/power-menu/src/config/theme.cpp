#include "config/config.hpp"
#include "config/table.hpp"

#include <QByteArray>
#include <QColor>
#include <QRegularExpression>
#include <QString>
#include <ryx/result.hpp>

namespace power::config {
namespace {

ryx::Result<QColor, QString> _theme(const toml::table& document)
{
  const auto* theme = document["theme"].as_table();
  if (document.size() != 1 || theme == nullptr || theme->size() != 1) {
    return ryx::err(QStringLiteral("expected only confirm in [theme]"));
  }
  static const QRegularExpression hex(QStringLiteral(R"(\A#[0-9a-fA-F]{6}\z)"));
  const auto value = text((*theme)["confirm"]);
  if (!hex.match(value).hasMatch()) {
    return ryx::err(QStringLiteral("theme.confirm must be #RRGGBB"));
  }
  return ryx::ok(QColor(value));
}

}

ryx::Result<QColor, QString> parse_theme(const QByteArray& document)
{
  return parse_table(document).and_then(_theme);
}

}
