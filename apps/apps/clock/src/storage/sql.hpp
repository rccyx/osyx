#ifndef CLOCK_STORAGE_SQL_HPP
#define CLOCK_STORAGE_SQL_HPP

#include <memory>
#include <optional>
#include <ryx/result.hpp>
#include <span>
#include <sqlite3.h>
#include <string>
#include <string_view>
#include <system_error>
#include <utility>

namespace clock_app::sql {
class SqliteCategory final : public std::error_category
{
public:
  [[nodiscard]] const char* name() const noexcept override
  {
    return "sqlite";
  }

  [[nodiscard]] std::string message(int code) const override
  {
    return sqlite3_errstr(code);
  }
};

inline std::error_code error(sqlite3* db, int code)
{
  static const SqliteCategory category;
  return {db == nullptr ? code : sqlite3_extended_errcode(db), category};
}

inline ryx::Result<void, std::error_code> exec(sqlite3* db, const char* query)
{
  const auto code = sqlite3_exec(db, query, nullptr, nullptr, nullptr);
  if (code != SQLITE_OK) {
    return ryx::err(error(db, code));
  }
  return ryx::ok();
}

class Statement final
{
private:
  struct Finalize
  {
    void operator()(sqlite3_stmt* statement) const
    {
      (void)sqlite3_finalize(statement);
    }
  };

  sqlite3* _db;
  std::unique_ptr<sqlite3_stmt, Finalize> _stmt;

  Statement(sqlite3* db, sqlite3_stmt* statement)
      : _db(db)
      , _stmt(statement)
  {
  }

public:
  [[nodiscard]] static ryx::Result<Statement, std::error_code>
  prepare(sqlite3* db, const char* query)
  {
    sqlite3_stmt* statement{};
    const auto code = sqlite3_prepare_v2(db, query, -1, &statement, nullptr);
    if (code != SQLITE_OK) {
      return ryx::err(error(db, code));
    }
    return ryx::ok(Statement(db, statement));
  }

  [[nodiscard]] ryx::Result<bool, std::error_code> next() const
  {
    const auto code = sqlite3_step(_stmt.get());
    if (code == SQLITE_ROW) {
      return ryx::ok(true);
    }
    if (code == SQLITE_DONE) {
      return ryx::ok(false);
    }
    return ryx::err(error(_db, code));
  }

  [[nodiscard]] ryx::Result<void, std::error_code> execute() const
  {
    const auto code = sqlite3_step(_stmt.get());
    if (code != SQLITE_DONE) {
      return ryx::err(code == SQLITE_ROW
                          ? std::make_error_code(std::errc::invalid_argument)
                          : error(_db, code));
    }
    const auto reset = sqlite3_reset(_stmt.get());
    if (reset != SQLITE_OK) {
      return ryx::err(error(_db, reset));
    }
    return ryx::ok();
  }

  [[nodiscard]] sqlite3_int64 number(int column) const
  {
    return sqlite3_column_int64(_stmt.get(), column);
  }

  [[nodiscard]] std::string text(int column) const
  {
    const auto* value = sqlite3_column_text(_stmt.get(), column);
    // NOLINTNEXTLINE(cppcoreguidelines-pro-type-reinterpret-cast)
    return value == nullptr ? std::string{} : reinterpret_cast<const char*>(value);
  }

  [[nodiscard]] ryx::Result<void, std::error_code>
  bind(std::span<const sqlite3_int64> values,
       std::optional<std::string_view> boot_id) const
  {
    int parameter = 1;
    for (const auto value : values) {
      if (auto code = sqlite3_bind_int64(_stmt.get(), parameter++, value);
          code != SQLITE_OK)
      {
        return ryx::err(error(_db, code));
      }
    }
    if (boot_id) {
      const auto code =
          sqlite3_bind_text(_stmt.get(), parameter, boot_id->data(),
                            static_cast<int>(boot_id->size()), nullptr);
      if (code != SQLITE_OK) {
        return ryx::err(error(_db, code));
      }
    }
    return ryx::ok();
  }
};

inline ryx::Result<std::optional<Statement>, std::error_code>
first_row(sqlite3* db, const char* query)
{
  return Statement::prepare(db, query).and_then([](Statement&& row) {
    return row.next().transform([&row](bool found) {
      return found ? std::optional(std::move(row)) : std::nullopt;
    });
  });
}

class Transaction final
{
private:
  sqlite3* _db{};
  bool _active{};

public:
  explicit Transaction(sqlite3* db)
      : _db(db)
  {
  }
  ~Transaction()
  {
    if (_active) {
      [[maybe_unused]] const auto rolled_back = exec(_db, "ROLLBACK");
    }
  }
  Transaction(const Transaction&) = delete;
  Transaction& operator=(const Transaction&) = delete;
  Transaction(Transaction&&) = delete;
  Transaction& operator=(Transaction&&) = delete;

  [[nodiscard]] ryx::Result<void, std::error_code> begin()
  {
    auto result = exec(_db, "BEGIN IMMEDIATE");
    _active = result.has_value();
    return result;
  }
  [[nodiscard]] ryx::Result<void, std::error_code> commit()
  {
    auto result = exec(_db, "COMMIT");
    if (result) {
      _active = false;
    }
    return result;
  }
};

struct Update
{
  const char* query;
  std::span<const sqlite3_int64> values;
  std::optional<std::string_view> boot_id;
};

inline ryx::Result<void, std::error_code> update(sqlite3* db, const Update& update)
{
  return Statement::prepare(db, update.query)
      .and_then([&](const Statement& statement) {
        return statement.bind(update.values, update.boot_id).and_then([&] {
          return statement.execute();
        });
      });
}
}
#endif
