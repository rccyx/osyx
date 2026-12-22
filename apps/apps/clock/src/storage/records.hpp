#ifndef CLOCK_STORAGE_RECORDS_HPP
#define CLOCK_STORAGE_RECORDS_HPP

#include "model/model.hpp"
#include "storage/stamp.hpp"

#include <cstddef>
#include <functional>
#include <optional>
#include <ryx/result.hpp>
#include <system_error>
#include <vector>

struct sqlite3;

namespace clock_app::records {
struct Loaded
{
  Snapshot view;
  std::vector<Lap> laps;
  Milliseconds timer_expiry{};
  Milliseconds stopwatch_expiry{};
  std::reference_wrapper<const Stamp> now;
};

struct Saved
{
  Snapshot view;
  Milliseconds timer_expiry;
  Milliseconds stopwatch_expiry;
  std::reference_wrapper<const Stamp> now;
  bool preferences;
  bool timer;
  bool stopwatch;
  bool appended_lap;
  std::optional<std::size_t> deleted_lap;
};

ryx::Result<Loaded, std::error_code> read(sqlite3* db, const Stamp& now);
ryx::Result<void, std::error_code> write(sqlite3* db, const Saved& saved);
}

#endif
