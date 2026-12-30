#include "config.hpp"

#include "settings/table.hpp"

#include <QByteArray>
#include <QDir>
#include <QString>
#include <ryx/result.hpp>

namespace voice::config {
namespace {

ryx::Result<QDir, QString> _folder(const toml::table& document)
{
  auto folder = osyx::settings::text(document["folder"]);
  if (folder.startsWith("~/")) {
    folder = QDir::home().filePath(folder.mid(2));
  }
  if (document.size() != 1 || !QDir::isAbsolutePath(folder)) {
    return ryx::err(QStringLiteral("expected only folder, a full path or ~/"));
  }
  return ryx::ok(QDir(folder));
}

}

QString path(const QString& file)
{
  return QDir::home().filePath(".config/osyx/voice-recorder/" + file);
}

ryx::Result<QDir, QString> parse_folder(const QByteArray& document)
{
  return osyx::settings::parse_table(document).and_then(_folder);
}

}
