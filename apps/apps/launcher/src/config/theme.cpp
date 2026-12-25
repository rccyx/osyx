#include "config/config.hpp"
#include "config/document.hpp"
#include "config/table.hpp"

#include <QRegularExpression>
#include <QString>
#include <array>
#include <ryx/result.hpp>
#include <utility>

namespace launcher::config {
namespace {

ryx::Result<Theme, QString> _theme(const toml::table& doc, const QString& path)
{
  const auto* table = doc["theme"].as_table();
  if (doc.size() != 1 || table == nullptr || table->size() != 6) {
    return ryx::err(path + ": expected six [theme] colors");
  }
  Theme theme;
  const std::array fields{
      std::pair{"background", &Theme::background},
      std::pair{"surface",    &Theme::surface   },
      std::pair{"foreground", &Theme::foreground},
      std::pair{"muted",      &Theme::muted     },
      std::pair{"accent",     &Theme::accent    },
      std::pair{"border",     &Theme::border    }
  };
  static const QRegularExpression hex(QStringLiteral(R"(\A#[0-9a-fA-F]{6}\z)"));
  for (const auto& [key, member] : fields) {
    const auto value = text((*table)[key]);
    if (!hex.match(value).hasMatch()) {
      return ryx::err(path + ": theme." + QString::fromLatin1(key) +
                      " must be #RRGGBB");
    }
    theme.*member = QColor(value);
  }
  return ryx::ok(theme);
}

}

ryx::Result<Theme, QString> parse_theme(const Document& document)
{
  return parse_table(document).and_then(
      [&](const toml::table& doc) { return _theme(doc, document.path); });
}

}
