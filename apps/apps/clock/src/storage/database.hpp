#ifndef CLOCK_STORAGE_DATABASE_HPP
#define CLOCK_STORAGE_DATABASE_HPP

#include "storage/session.hpp"

#include <filesystem>
#include <memory>
#include <ryx/result.hpp>
#include <system_error>

struct sqlite3;

namespace clock_app {
class Database final
{
  friend class Session;

private:
  struct Close
  {
    void operator()(sqlite3* db) const;
  };

  std::unique_ptr<sqlite3, Close> _db;

public:
  Database() = default;
  ~Database() = default;
  Database(const Database&) = delete;
  Database& operator=(const Database&) = delete;
  Database(Database&&) = delete;
  Database& operator=(Database&&) = delete;
  [[nodiscard]] ryx::Result<void, std::error_code>
  open(const std::filesystem::path& file);
  [[nodiscard]] ryx::Result<Session, std::error_code> load(const Stamp& now) const;

private:
  [[nodiscard]] ryx::Result<void, std::error_code>
  _save(const Session& session, const Session::Changes& changes) const;
};
}

#endif
