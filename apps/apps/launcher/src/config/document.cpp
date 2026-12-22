#include "config/document.hpp"

#include <QFile>
#include <QFileDevice>
#include <QIODevice>
#include <QString>
#include <ryx/result.hpp>
#include <utility>

namespace launcher::config {

ryx::Result<Document, ReadError> read(const QString& path)
{
  QFile file(path);
  if (!file.open(QIODevice::ReadOnly)) {
    return ryx::err(ReadError{.message = path + ": " + file.errorString(),
                              .cause = file.error()});
  }
  auto bytes = file.read(MAX_DOCUMENT_BYTES + 1);
  if (file.error() != QFileDevice::NoError) {
    return ryx::err(ReadError{.message = path + ": " + file.errorString(),
                              .cause = file.error()});
  }
  return ryx::ok(Document{.path = path, .bytes = std::move(bytes)});
}

}
