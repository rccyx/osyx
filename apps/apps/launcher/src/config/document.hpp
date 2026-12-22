#ifndef LAUNCHER_CONFIG_DOCUMENT_HPP
#define LAUNCHER_CONFIG_DOCUMENT_HPP

#include <QByteArray>
#include <QFileDevice>
#include <QString>
#include <ryx/result.hpp>

namespace launcher::config {

inline constexpr qint64 MAX_DOCUMENT_BYTES = 4LL * 1024 * 1024;

struct Document
{
  QString path;
  QByteArray bytes;
};

struct ReadError
{
  QString message;
  QFileDevice::FileError cause;
};

[[nodiscard]] ryx::Result<Document, ReadError> read(const QString& path);

}

#endif
