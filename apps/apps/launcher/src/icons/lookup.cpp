#include "icons/lookup.hpp"

#include <QDir>
#include <QFileInfo>
#include <QRegularExpression>
#include <QString>
#include <QStringList>
#include <QUrl>
#include <Qt>

namespace launcher {

bool valid_icon(const QString& name)
{
  static const QRegularExpression pattern(
      QStringLiteral(R"(\A[A-Za-z0-9_-][A-Za-z0-9_.-]*\z)"));
  return pattern.match(name).hasMatch() &&
         !name.endsWith(QStringLiteral(".svg"), Qt::CaseInsensitive) &&
         !name.endsWith(QStringLiteral(".png"), Qt::CaseInsensitive);
}

QUrl resolve_icon(const QStringList& directories, const QString& basename)
{
  if (!valid_icon(basename)) {
    return {};
  }
  for (const auto& directory : directories) {
    const auto root = QFileInfo(directory).canonicalFilePath();
    const QFileInfo file(
        QDir(directory).filePath(basename + QStringLiteral(".svg")));
    const auto path = file.canonicalFilePath();
    if (!root.isEmpty() && file.isFile() && file.isReadable() &&
        path.startsWith(root + QDir::separator()))
    {
      return QUrl::fromLocalFile(path);
    }
  }
  return {};
}

}
