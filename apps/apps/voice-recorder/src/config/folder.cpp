#include "config/config.hpp"
#include "config/table.hpp"

#include <QByteArray>
#include <QDir>
#include <QString>
#include <ryx/result.hpp>

namespace voice::config {
namespace {

ryx::Result<QDir, QString> _folder(const toml::table& document)
{
  auto path = text(document["folder"]);
  if (path.startsWith("~/")) {
    path = QDir::home().filePath(path.mid(2));
  }
  if (document.size() != 1 || !QDir::isAbsolutePath(path)) {
    return ryx::err(QStringLiteral("expected only folder, a full path or ~/"));
  }
  return ryx::ok(QDir(path));
}

}

ryx::Result<QDir, QString> parse_folder(const QByteArray& document)
{
  return parse_table(document).and_then(_folder);
}

}
