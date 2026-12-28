#include "jobs/state.hpp"

#include <QByteArray>
#include <QDir>
#include <QFile>
#include <QFileDevice>
#include <QIODevice>
#include <QJsonDocument>
#include <QJsonObject>
#include <QJsonParseError>
#include <QLockFile>
#include <QSaveFile>
#include <QString>
#include <memory>
#include <ryx/result.hpp>
#include <utility>

namespace power::jobs {

ryx::Result<Lock, QLockFile::LockError> take_lock(const QDir& directory)
{
  constexpr int PATIENCE = 1000;
  auto lock = std::make_unique<QLockFile>(directory.filePath("state.lock"));
  if (!lock->tryLock(PATIENCE)) {
    return ryx::err(lock->error());
  }
  return ryx::ok(std::move(lock));
}

ryx::Result<QByteArray, QString> read_state(const QString& path)
{
  QFile file(path);
  if (!file.exists()) {
    return ryx::ok(QByteArray("{}"));
  }
  if (!file.open(QIODevice::ReadOnly)) {
    return ryx::err(file.errorString());
  }
  auto bytes = file.readAll();
  if (file.error() != QFileDevice::NoError) {
    return ryx::err(file.errorString());
  }
  return ryx::ok(std::move(bytes));
}

ryx::Result<QJsonObject, QJsonParseError> parse_state(const QByteArray& bytes)
{
  QJsonParseError error{};
  const auto document = QJsonDocument::fromJson(bytes, &error);
  if (error.error != QJsonParseError::NoError) {
    return ryx::err(error);
  }
  if (!document.isObject()) {
    return ryx::err(
        QJsonParseError{.offset = 0, .error = QJsonParseError::IllegalValue});
  }
  return ryx::ok(document.object());
}

ryx::Result<void, QString> save_state(const QString& path,
                                      const QJsonObject& state)
{
  QSaveFile file(path);
  const auto bytes = QJsonDocument(state).toJson(QJsonDocument::Compact);
  if (!file.open(QIODevice::WriteOnly) || file.write(bytes) != bytes.size() ||
      !file.commit())
  {
    return ryx::err(path + ": " + file.errorString());
  }
  return ryx::ok();
}

}
