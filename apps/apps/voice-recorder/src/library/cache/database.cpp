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
  auto connection = QSqlDatabase::addDatabase("QSQLITE", CONNECTION);
  connection.setDatabaseName(path);
  connection.setConnectOptions("QSQLITE_BUSY_TIMEOUT=1000");
  if (!connection.open()) {
    return ryx::err(connection.lastError().text());
  }
  return ryx::ok();
}

ryx::Result<QSqlQuery, QString> Database::run(const Statement& statement) const
{
  QSqlQuery query(QSqlDatabase::database(CONNECTION));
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
  QSqlDatabase::removeDatabase(CONNECTION);
}

}
