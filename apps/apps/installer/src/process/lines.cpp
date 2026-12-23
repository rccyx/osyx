#include "process/lines.hpp"

#include <QByteArray>
#include <QRegularExpression>
#include <QString>
#include <QStringList>

namespace osyx::process {

namespace {

QString _shown(const QByteArray& raw)
{
  static const QRegularExpression escapes(
      QStringLiteral("\x1b(\\[[0-9;?]*[A-Za-z]|\\][^\x07]*\x07|[()].)"));
  const QString text = QString::fromUtf8(raw).remove(escapes).trimmed();
  return text.section('\r', -1).trimmed();
}

}

QStringList take_lines(QByteArray& buffer)
{
  const qsizetype end = buffer.lastIndexOf('\n');
  if (end < 0) {
    return {};
  }
  QStringList lines;
  for (const QByteArray& raw : buffer.first(end).split('\n')) {
    const QString line = _shown(raw);
    if (!line.isEmpty()) {
      lines << line;
    }
  }
  buffer.remove(0, end + 1);
  return lines;
}

}
