#ifndef VOICE_LIBRARY_CACHE_QUERIES_HPP
#define VOICE_LIBRARY_CACHE_QUERIES_HPP

namespace voice::queries {

inline constexpr auto CREATE = R"sql(
CREATE TABLE IF NOT EXISTS recordings (
  name TEXT PRIMARY KEY,
  changed_ms INTEGER NOT NULL,
  size INTEGER NOT NULL,
  seconds REAL NOT NULL,
  wave BLOB NOT NULL
) STRICT
)sql";

inline constexpr auto FIND = R"sql(
SELECT seconds, wave FROM recordings
WHERE name = ? AND changed_ms = ? AND size = ?
)sql";

inline constexpr auto SAVE = R"sql(
INSERT OR REPLACE INTO recordings (name, changed_ms, size, seconds, wave)
VALUES (?, ?, ?, ?, ?)
)sql";

inline constexpr auto FORGET = R"sql(
DELETE FROM recordings WHERE name = ?
)sql";

}

#endif
