#ifndef CLOCK_STORAGE_SESSION_HPP
#define CLOCK_STORAGE_SESSION_HPP

#include "model/model.hpp"
#include "storage/stamp.hpp"

#include <cstddef>
#include <functional>
#include <optional>
#include <ryx/result.hpp>
#include <system_error>

namespace clock_app {
struct Maintenance
{
  bool modified{};
  bool completed{};
};

class Database;

class Session final
{
  friend class Database;

private:
  struct Changes
  {
    std::reference_wrapper<const Stamp> now;
    bool preferences{};
    bool timer{};
    bool stopwatch{};
    bool appended_lap{};
    std::optional<std::size_t> deleted_lap;
  };

  std::reference_wrapper<const Database> _database;
  State _state;
  Milliseconds _timer_expiry{};
  Milliseconds _stopwatch_expiry{};

  explicit Session(const Database& database);

public:
  [[nodiscard]] Snapshot snapshot(Milliseconds now) const;
  [[nodiscard]] Milliseconds next_due(Milliseconds now) const;
  [[nodiscard]] ryx::Result<Maintenance, std::error_code>
  maintain(const Stamp& now);

  [[nodiscard]] ryx::Result<void, std::error_code> apply(const Stamp& now,
                                                         const Command& command);

private:
  [[nodiscard]] ryx::Result<Maintenance, std::error_code>
  _maintain(const Stamp& now);
  [[nodiscard]] ryx::Result<void, std::error_code>
  _persist(const Changes& changes);
  [[nodiscard]] Changes _changes(const Snapshot& before, const Stamp& now);
};
}

#endif
