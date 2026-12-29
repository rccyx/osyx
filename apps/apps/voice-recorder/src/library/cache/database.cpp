#include "library/cache/database.hpp"

#include <QSqlDatabase>
#include <QSqlError>
#include <QSqlQuery>
#include <QString>
#include <ryx/result.hpp>
#include <utility>

namespace voice {
namespace {

constexpr auto CONNECTION = "recordings";

}

Database::~Database()
{
  close();
}

ryx::Result<void, QString> Database::open(const QString& path)
{
  _connection = QSqlDatabase::addDatabase("QSQLITE", CONNECTION);
  _connection.setDatabaseName(path);
  _connection.setConnectOptions("QSQLITE_BUSY_TIMEOUT=1000");
  if (!_connection.open()) {
    return ryx::err(_connection.lastError().text());
  }
  return ryx::ok();
}

ryx::Result<QSqlQuery, QString> Database::run(const Statement& statement) const
{
  QSqlQuery query(_connection);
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

void Database::close()
{
  _connection = QSqlDatabase();
  QSqlDatabase::removeDatabase(CONNECTION);
}

}
