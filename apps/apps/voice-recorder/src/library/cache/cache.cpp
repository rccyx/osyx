#include "library/cache/cache.hpp"

#include "audio/meter.hpp"
#include "library/cache/queries.hpp"
#include "library/recording.hpp"

#include <QByteArray>
#include <QList>
#include <QSqlDatabase>
#include <QSqlError>
#include <QSqlQuery>
#include <QString>
#include <QtTypes>
#include <cstddef>
#include <cstring>
#include <optional>
#include <ryx/result.hpp>
#include <utility>

namespace voice {
namespace {

constexpr auto CONNECTION = "recordings";

QList<float> _bars(const QByteArray& bytes)
{
  QList<float> bars(bytes.size() / qsizetype{sizeof(float)});
  std::memcpy(bars.data(), bytes.constData(),
              static_cast<std::size_t>(bars.size()) * sizeof(float));
  return bars;
}

}

Cache::~Cache()
{
  _close();
}

ryx::Result<void, QString> Cache::_connect(const QString& path)
{
  _database = QSqlDatabase::addDatabase("QSQLITE", CONNECTION);
  _database.setDatabaseName(path);
  _database.setConnectOptions("QSQLITE_BUSY_TIMEOUT=1000");
  if (!_database.open()) {
    return ryx::err(_database.lastError().text());
  }
  return _run({.sql = queries::CREATE, .values = {}})
      .and_then([this](const QSqlQuery&) { return _run(_find({})); })
      .transform([](const QSqlQuery&) {});
}

void Cache::_close()
{
  _database = QSqlDatabase();
  QSqlDatabase::removeDatabase(CONNECTION);
}

ryx::Result<QSqlQuery, QString> Cache::_run(const Statement& statement) const
{
  QSqlQuery query(_database);
  if (!query.prepare(statement.sql)) {
    return ryx::err(query.lastError().text());
  }
  for (const auto& value : statement.values) {
    query.addBindValue(value);
  }
  if (!query.exec()) {
    return ryx::err(query.lastError().text());
  }
  return ryx::ok(std::move(query));
}

Cache::Statement Cache::_find(const Recording& recording)
{
  return {
      .sql = queries::FIND,
      .values = {recording.name, recording.changed.toMSecsSinceEpoch(),
                 recording.size}
  };
}

std::optional<audio::Waveform> Cache::_stored(QSqlQuery& query)
{
  if (!query.next()) {
    return std::nullopt;
  }
  return audio::Waveform{.seconds = query.value("seconds").toDouble(),
                         .bars = _bars(query.value("wave").toByteArray())};
}

QByteArray Cache::_bytes(const QList<float>& bars)
{
  QByteArray bytes(bars.size() * qsizetype{sizeof(float)}, '\0');
  std::memcpy(bytes.data(), bars.constData(),
              static_cast<std::size_t>(bytes.size()));
  return bytes;
}

}
