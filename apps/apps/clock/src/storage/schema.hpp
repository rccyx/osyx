#ifndef CLOCK_STORAGE_SCHEMA_HPP
#define CLOCK_STORAGE_SCHEMA_HPP

namespace clock_app::sql {
inline constexpr const char* SCHEMA = R"sql(
CREATE TABLE IF NOT EXISTS preferences (
  id INTEGER PRIMARY KEY CHECK (id=1),
  mode INTEGER NOT NULL CHECK (mode BETWEEN 0 AND 2),
  duration_seconds INTEGER NOT NULL CHECK (duration_seconds BETWEEN 0 AND 86399),
  unit INTEGER NOT NULL CHECK (unit BETWEEN 0 AND 2)
) STRICT;
CREATE TABLE IF NOT EXISTS timer (
  id INTEGER PRIMARY KEY CHECK (id=1),
  phase INTEGER NOT NULL CHECK (phase BETWEEN 1 AND 3),
  duration_ms INTEGER NOT NULL CHECK (duration_ms BETWEEN 1 AND 86399000),
  remaining_ms INTEGER NOT NULL CHECK (remaining_ms BETWEEN 0 AND duration_ms),
  anchor_boot_ms INTEGER NOT NULL
    CHECK (anchor_boot_ms BETWEEN 0 AND 9000000000000000),
  anchor_wall_ms INTEGER NOT NULL
    CHECK (anchor_wall_ms BETWEEN 0 AND 9000000000000000),
  ttl_ms INTEGER NOT NULL CHECK (ttl_ms BETWEEN 0 AND 86400000),
  boot_id TEXT NOT NULL CHECK (length(boot_id)=36)
) STRICT;
CREATE TABLE IF NOT EXISTS stopwatch (
  id INTEGER PRIMARY KEY CHECK (id=1),
  running INTEGER NOT NULL CHECK (running IN (0,1)),
  elapsed_ms INTEGER NOT NULL CHECK (elapsed_ms BETWEEN 0 AND 3153600000000),
  anchor_boot_ms INTEGER NOT NULL
    CHECK (anchor_boot_ms BETWEEN 0 AND 9000000000000000),
  anchor_wall_ms INTEGER NOT NULL
    CHECK (anchor_wall_ms BETWEEN 0 AND 9000000000000000),
  ttl_ms INTEGER NOT NULL CHECK (ttl_ms BETWEEN 0 AND 86400000),
  boot_id TEXT NOT NULL CHECK (length(boot_id)=36)
) STRICT;
CREATE TABLE IF NOT EXISTS laps (
  stopwatch_id INTEGER NOT NULL REFERENCES stopwatch(id) ON DELETE CASCADE,
  lap_no INTEGER NOT NULL CHECK (lap_no BETWEEN 1 AND 10000),
  split_ms INTEGER NOT NULL CHECK (split_ms >= 0),
  total_ms INTEGER NOT NULL CHECK (total_ms BETWEEN split_ms AND 3153600000000),
  PRIMARY KEY (stopwatch_id, lap_no)
) STRICT;
INSERT OR IGNORE INTO preferences (id, mode, duration_seconds, unit)
VALUES (1, 0, 1500, 1);
PRAGMA user_version=1;
)sql";
}
#endif
