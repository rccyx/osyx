#ifndef HERALD_HISTORY_H
#define HERALD_HISTORY_H

#include <sqlite3.h>
#include <stdint.h>

struct saved_card
{
  uint32_t id;
  // seconds since 1970
  int64_t time;
  const char* json;
};

enum
{
  // about 160 a day for a month, more than that is a program gone wrong
  MAX_SAVED = 5000,
  STATEMENTS = 7
};

// every card of the last days, in one SQLite file. whatever is deleted is
// also wiped from the disk
struct history
{
  sqlite3* db;
  sqlite3_stmt* statements[STATEMENTS];
  // how long a card is kept, in seconds
  unsigned lifetime;
  int64_t pruned;
};

// everything that can fail returns what SQLite said, SQLITE_OK when it worked.
// a failure still opens a history, one that's gone when herald stops
__attribute__((warn_unused_result)) int history_open(struct history* history,
                                                     const char* path);
void history_close(struct history* history);
void history_report(const char* operation, int rc);

// the highest ID in there, so new cards never share one with an old card
__attribute__((warn_unused_result)) int history_last(struct history* history,
                                                     uint32_t* id);
// a card with the same ID gets replaced
__attribute__((warn_unused_result)) int history_save(struct history* history,
                                                     struct saved_card card);
__attribute__((warn_unused_result)) int history_remove(struct history* history,
                                                       uint32_t id);
__attribute__((warn_unused_result)) int history_clear(struct history* history);
// how long cards are kept. the ones past it go right away
__attribute__((warn_unused_result)) int history_keep(struct history* history,
                                                     unsigned lifetime);
// the whole history as one line for the window. the caller frees it
__attribute__((warn_unused_result)) int history_read(struct history* history,
                                                     char** line);

// the Do Not Disturb that's on, it has to survive a restart. the caller frees
// the name, and gets NULL when none was ever saved
__attribute__((warn_unused_result)) int
history_load_dnd(struct history* history, char** name);
__attribute__((warn_unused_result)) int
history_save_dnd(struct history* history, const char* name);
#endif
