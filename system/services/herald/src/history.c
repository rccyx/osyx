#include "history.h"

#include <stdio.h>
#include <string.h>
#include <time.h>
#include <unistd.h>

enum
{
  DAY = 24 * 60 * 60
};

// WAL without a sync for each card keeps saving one under a millisecond. a
// power cut can lose the last few, never the file. nobody else opens it, and
// the exclusive lock saves a shared memory file
static const char SETUP[] =
    "PRAGMA locking_mode = EXCLUSIVE;"
    "PRAGMA journal_mode = WAL;"
    "PRAGMA synchronous = NORMAL;"
    "PRAGMA secure_delete = ON;"
    "CREATE TABLE IF NOT EXISTS cards("
    "  id INTEGER PRIMARY KEY, time INTEGER NOT NULL, card TEXT NOT NULL"
    ") STRICT;"
    "CREATE INDEX IF NOT EXISTS cards_time ON cards(time);"
    "CREATE TABLE IF NOT EXISTS state("
    "  name TEXT PRIMARY KEY, value TEXT NOT NULL"
    ") STRICT, WITHOUT ROWID;";

enum statement
{
  LAST,
  SAVE,
  REMOVE,
  PRUNE,
  READ,
  LOAD_DND,
  SAVE_DND
};

static const char* const QUERIES[STATEMENTS] = {
    [LAST] = "SELECT coalesce(max(id), 0) FROM cards",
    [SAVE] = "INSERT OR REPLACE INTO cards(id, time, card) VALUES(?1, ?2, ?3)",
    [REMOVE] = "DELETE FROM cards WHERE id = ?1",
    [PRUNE] = "DELETE FROM cards WHERE time < ?1 OR id IN (SELECT id FROM cards"
              " ORDER BY time DESC, id DESC LIMIT -1 OFFSET ?2)",
    // cards are JSON already, so SQLite can join them into the whole message
    [READ] = "SELECT '{\"type\":\"history\",\"cards\":[' ||"
             " coalesce(group_concat(card, ',' ORDER BY time, id), '') ||"
             " ']}' || char(10) FROM cards",
    [LOAD_DND] = "SELECT value FROM state WHERE name = 'dnd'",
    [SAVE_DND] = "INSERT OR REPLACE INTO state(name, value) VALUES('dnd', ?1)"};

// for the ones that change something and answer nothing
static int finish_(sqlite3_stmt* statement)
{
  const int rc = sqlite3_step(statement);
  sqlite3_reset(statement);
  // the text a statement was given belongs to the caller
  sqlite3_clear_bindings(statement);
  return rc == SQLITE_DONE ? SQLITE_OK : rc;
}

// a deleted card would stay readable in the WAL file until SQLite reuses it
static int wipe_(struct history* history)
{
  return sqlite3_exec(history->db, "PRAGMA wal_checkpoint(TRUNCATE)", NULL,
                      NULL, NULL);
}

static int open_(struct history* history, const char* path)
{
  *history = (struct history){0};
  int rc = sqlite3_open_v2(path, &history->db,
                           SQLITE_OPEN_READWRITE | SQLITE_OPEN_CREATE |
                               SQLITE_OPEN_NOMUTEX | SQLITE_OPEN_EXRESCODE,
                           NULL);
  if (rc == SQLITE_OK)
    rc = sqlite3_exec(history->db, SETUP, NULL, NULL, NULL);
  for (size_t i = 0; rc == SQLITE_OK && i < STATEMENTS; i++)
    rc = sqlite3_prepare_v3(history->db, QUERIES[i], -1,
                            SQLITE_PREPARE_PERSISTENT, &history->statements[i],
                            NULL);
  return rc;
}

int history_open(struct history* history, const char* path)
{
  const int rc = open_(history, path);
  if (rc == SQLITE_OK)
    return rc;
  history_close(history);
  // without memory for this one either, every call after it says so itself
  if (open_(history, ":memory:") != SQLITE_OK)
    history_close(history);
  return rc;
}

void history_close(struct history* history)
{
  for (size_t i = 0; i < STATEMENTS; i++)
    sqlite3_finalize(history->statements[i]);
  sqlite3_close(history->db);
  *history = (struct history){0};
}

void history_report(const char* operation, int rc)
{
  if (rc != SQLITE_OK)
    dprintf(STDERR_FILENO, "herald: %s: %s\n", operation, sqlite3_errstr(rc));
}

int history_last(struct history* history, uint32_t* id)
{
  sqlite3_stmt* statement = history->statements[LAST];
  const int rc = sqlite3_step(statement);
  if (rc == SQLITE_ROW)
    *id = (uint32_t)sqlite3_column_int64(statement, 0);
  sqlite3_reset(statement);
  return rc == SQLITE_ROW ? SQLITE_OK : rc;
}

static int prune_(struct history* history)
{
  sqlite3_stmt* statement = history->statements[PRUNE];
  history->pruned = time(NULL);
  int rc = sqlite3_bind_int64(statement, 1,
                              history->pruned - (int64_t)history->lifetime);
  if (rc == SQLITE_OK)
    rc = sqlite3_bind_int(statement, 2, MAX_SAVED);
  if (rc == SQLITE_OK)
    rc = finish_(statement);
  return rc == SQLITE_OK && sqlite3_changes(history->db) ? wipe_(history) : rc;
}

int history_keep(struct history* history, unsigned lifetime)
{
  history->lifetime = lifetime;
  return prune_(history);
}

int history_save(struct history* history, struct saved_card card)
{
  sqlite3_stmt* statement = history->statements[SAVE];
  int rc = sqlite3_bind_int64(statement, 1, card.id);
  if (rc == SQLITE_OK)
    rc = sqlite3_bind_int64(statement, 2, card.time);
  if (rc == SQLITE_OK)
    rc = sqlite3_bind_text(statement, 3, card.json, -1, SQLITE_STATIC);
  if (rc == SQLITE_OK)
    rc = finish_(statement);
  if (rc != SQLITE_OK || time(NULL) - history->pruned < DAY)
    return rc;
  return prune_(history);
}

int history_remove(struct history* history, uint32_t id)
{
  sqlite3_stmt* statement = history->statements[REMOVE];
  int rc = sqlite3_bind_int64(statement, 1, id);
  if (rc == SQLITE_OK)
    rc = finish_(statement);
  return rc == SQLITE_OK ? wipe_(history) : rc;
}

int history_clear(struct history* history)
{
  const int rc =
      sqlite3_exec(history->db, "DELETE FROM cards", NULL, NULL, NULL);
  return rc == SQLITE_OK ? wipe_(history) : rc;
}

// a copy of the text in the only column of the only row, or NULL without a row
static int read_text_(sqlite3_stmt* statement, char** text)
{
  *text = NULL;
  int rc = sqlite3_step(statement);
  if (rc == SQLITE_ROW) {
    const void* found = sqlite3_column_text(statement, 0);
    *text = found ? strdup(found) : NULL;
    rc = *text ? SQLITE_DONE : SQLITE_NOMEM;
  }
  sqlite3_reset(statement);
  return rc == SQLITE_DONE ? SQLITE_OK : rc;
}

int history_read(struct history* history, char** line)
{
  return read_text_(history->statements[READ], line);
}

int history_load_dnd(struct history* history, char** name)
{
  return read_text_(history->statements[LOAD_DND], name);
}

int history_save_dnd(struct history* history, const char* name)
{
  sqlite3_stmt* statement = history->statements[SAVE_DND];
  const int rc = sqlite3_bind_text(statement, 1, name, -1, SQLITE_STATIC);
  return rc == SQLITE_OK ? finish_(statement) : rc;
}
