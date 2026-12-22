#ifndef CLOCK_STORAGE_STORAGE_HPP
#define CLOCK_STORAGE_STORAGE_HPP

#include "storage/database.hpp"
#include "storage/lock.hpp"
#include "storage/session.hpp"
#include "storage/stamp.hpp"

#include <cstdint>
#include <filesystem>
#include <functional>
#include <optional>
#include <ryx/ryx.hpp>
#include <system_error>

namespace clock_app {
enum class StoreAccess : std::uint8_t
{
  interactive,
  worker
};

class Store final
{
private:
  static ryx::Result<void, std::error_code> _take_lock(Lock& lock,
                                                       StoreAccess access);
  std::optional<Lock> _lock;
  Database _database;

public:
  [[nodiscard]] ryx::Result<void, std::error_code>
  open(const std::filesystem::path& directory, StoreAccess access);
  [[nodiscard]] ryx::Result<Session, std::error_code> load(const Stamp& now) const;
};

struct Opening
{
  std::reference_wrapper<Store> store;
  std::filesystem::path directory;
  StoreAccess access;
};

[[nodiscard]] ryx::Result<std::filesystem::path, std::error_code>
state_directory();
[[nodiscard]] ryx::Result<std::optional<std::filesystem::path>, std::error_code>
saved_session(const std::filesystem::path& directory);

[[nodiscard]] inline auto locate_state()
{
  return ryx::run<"StateDirectoryFailed">(state_directory)
      .msg<"Cannot open the clock state directory">();
}

[[nodiscard]] inline auto locate_session(const std::filesystem::path& directory)
{
  return ryx::run<"SessionLookupFailed">(
             [directory] { return saved_session(directory); })
      .msg<"Cannot inspect clock state">()
      .ctx(directory);
}

[[nodiscard]] inline auto open_session(const Opening& opening)
{
  const auto& [store, directory, access] = opening;
  return ryx::run<"StoreOpenFailed">([store, directory, access] {
           return store.get().open(directory, access);
         })
      .msg<"Cannot open clock state">()
      .next<"ClockReadFailed">(clock_stamp)
      .msg<"Cannot read the system clock">()
      .next<"SessionLoadFailed">(
          [store](const Stamp& now) { return store.get().load(now); })
      .msg<"Cannot restore the clock session">()
      .ctx(directory);
}
}

#endif
