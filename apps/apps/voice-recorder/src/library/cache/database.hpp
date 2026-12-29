#ifndef VOICE_LIBRARY_CACHE_DATABASE_HPP
#define VOICE_LIBRARY_CACHE_DATABASE_HPP

#include <QSqlDatabase>
#include <QSqlQuery>
#include <QString>
#include <QVariantList>
#include <ryx/result.hpp>

namespace voice {

class Database final
{
private:
  QSqlDatabase _connection;

public:
  Database() = default;
  ~Database();
  Database(const Database&) = delete;
  Database& operator=(const Database&) = delete;
  Database(Database&&) = delete;
  Database& operator=(Database&&) = delete;

  struct Statement
  {
    QString sql;
    QVariantList values;
  };

  [[nodiscard]] ryx::Result<void, QString> open(const QString& path);
  [[nodiscard]] ryx::Result<QSqlQuery, QString>
  run(const Statement& statement) const;
  void close();
};

}

#endif
