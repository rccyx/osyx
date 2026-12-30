#include "settings/theme.hpp"

#include "settings/table.hpp"

#include <QByteArray>
#include <QColor>
#include <QRegularExpression>
#include <QString>
#include <array>
#include <ryx/result.hpp>
#include <utility>

namespace osyx::settings {
namespace {

ryx::Result<QColor, QString> _color(const toml::table& table, const char* key)
{
  static const QRegularExpression hex(QStringLiteral(R"(\A#[0-9a-fA-F]{6}\z)"));
  const auto value = text(table[key]);
  if (!hex.match(value).hasMatch()) {
    return ryx::err("theme." + QString::fromLatin1(key) + " must be #RRGGBB");
  }
  return ryx::ok(QColor(value));
}

ryx::Result<Theme, QString> _theme(const toml::table& doc)
{
  const auto* table = doc["theme"].as_table();
  const bool has_danger = table != nullptr && table->contains("danger");
  if (doc.size() != 1 || table == nullptr ||
      table->size() != (has_danger ? 7U : 6U))
  {
    return ryx::err(QStringLiteral("expected six [theme] colors"));
  }
  const std::array fields{
      std::pair{"background", &Theme::background},
      std::pair{"surface",    &Theme::surface   },
      std::pair{"foreground", &Theme::foreground},
      std::pair{"muted",      &Theme::muted     },
      std::pair{"accent",     &Theme::accent    },
      std::pair{"border",     &Theme::border    }
  };
  const auto put = [table](const char* key, auto member) {
    return [table, key, member](Theme theme) {
      return _color(*table, key).transform([&theme, member](const QColor& color) {
        theme.*member = color;
        return theme;
      });
    };
  };
  ryx::Result<Theme, QString> theme = ryx::ok(Theme{});
  for (const auto& [key, member] : fields) {
    theme = theme.and_then(put(key, member));
  }
  return has_danger ? theme.and_then(put("danger", &Theme::danger)) : theme;
}

}

ryx::Result<Theme, QString> parse_theme(const QByteArray& document)
{
  return parse_table(document).and_then(_theme);
}

}
