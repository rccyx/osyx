#include "storage/database.hpp"

#include "storage/records.hpp"
#include "storage/schema.hpp"
#include "storage/session.hpp"
#include "storage/sql.hpp"
#include "storage/stamp.hpp"

#include <cerrno>
#include <filesystem>
#include <memory>
#include <optional>
#include <ryx/result.hpp>
#include <sqlite3.h>
#include <sys/stat.h>
#include <system_error>
#include <utility>

namespace clock_app {
namespace {
ryx::Result<sqlite3_int64, std::error_code> _schema_version(sqlite3* db)
{
  return sql::first_row(db, "PRAGMA user_version")
      .and_then([](const std::optional<sql::Statement>& row)
                    -> ryx::Result<sqlite3_int64, std::error_code> {
        if (!row) {
          return ryx::err(std::make_error_code(std::errc::no_message));
        }
        return ryx::ok(row->number(0));
      });
}

ryx::Result<void, std::error_code> _create_schema(sqlite3* db)
{
  sql::Transaction transaction(db);
  return transaction.begin()
      .and_then([&] { return sql::exec(db, sql::SCHEMA); })
      .and_then([&] { return transaction.commit(); });
}

ryx::Result<void, std::error_code> _initialize_schema(sqlite3* db)
{
  return _schema_version(db).and_then(
      [db](sqlite3_int64 version) -> ryx::Result<void, std::error_code> {
        if (version == 1) {
          return ryx::ok();
        }
        if (version != 0) {
          return ryx::err(std::make_error_code(std::errc::protocol_not_supported));
        }
        return _create_schema(db);
      });
}

ryx::Result<void, std::error_code> _configure(sqlite3* db,
                                              const std::filesystem::path& file)
{
  if (chmod(file.c_str(), 0600) != 0) {
    const int reason = errno;
    return ryx::err(std::error_code(reason, std::generic_category()));
  }
  if (const auto code = sqlite3_busy_timeout(db, 2000); code != SQLITE_OK) {
    return ryx::err(sql::error(db, code));
  }
  return sql::exec(db, R"sql(
    PRAGMA foreign_keys = ON;
    PRAGMA journal_mode = DELETE;
    PRAGMA synchronous = FULL;
    PRAGMA secure_delete = ON;
  )sql")
      .and_then([&] { return _initialize_schema(db); });
}
}

void Database::Close::operator()(sqlite3* db) const
{
  (void)sqlite3_close(db);
}

ryx::Result<void, std::error_code>
Database::open(const std::filesystem::path& file)
{
  if (_db) {
    return ryx::err(std::make_error_code(std::errc::device_or_resource_busy));
  }
  sqlite3* handle{};
  constexpr auto flags =
      SQLITE_OPEN_READWRITE | SQLITE_OPEN_CREATE | SQLITE_OPEN_NOFOLLOW;
  const auto code = sqlite3_open_v2(file.c_str(), &handle, flags, nullptr);
  std::unique_ptr<sqlite3, Close> db(handle);
  if (code != SQLITE_OK) {
    return ryx::err(sql::error(db.get(), code));
  }
  return _configure(db.get(), file).transform([&] { _db = std::move(db); });
}

ryx::Result<Session, std::error_code> Database::load(const Stamp& now) const
{
  if (_db == nullptr) {
    return ryx::err(std::make_error_code(std::errc::bad_file_descriptor));
  }
  return records::read(_db.get(), now).transform([&](records::Loaded loaded) {
    loaded.view.laps = loaded.laps;
    Session session(*this);
    session._state.restore(loaded.view, now.boot);
    session._timer_expiry = loaded.timer_expiry;
    session._stopwatch_expiry = loaded.stopwatch_expiry;
    return session;
  });
}

ryx::Result<void, std::error_code>
Database::_save(const Session& session, const Session::Changes& changes) const
{
  const auto& now = changes.now.get();
  return records::write(_db.get(), {.view = session.snapshot(now.boot),
                                    .timer_expiry = session._timer_expiry,
                                    .stopwatch_expiry = session._stopwatch_expiry,
                                    .now = now,
                                    .preferences = changes.preferences,
                                    .timer = changes.timer,
                                    .stopwatch = changes.stopwatch,
                                    .appended_lap = changes.appended_lap,
                                    .deleted_lap = changes.deleted_lap});
}
}
