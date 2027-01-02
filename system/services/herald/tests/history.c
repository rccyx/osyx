#include "history.h"

#include "check.h"

#include <stdbool.h>
#include <string.h>
#include <systemd/sd-json.h>
#include <time.h>

enum
{
  DAY = 86400
};

struct place
{
  char folder[32];
  char *file, *wal;
};

static struct place place_(void)
{
  struct place place = {.folder = "/tmp/herald-history-XXXXXX"};
  check(mkdtemp(place.folder));
  check(asprintf(&place.file, "%s/history.db", place.folder) > 0);
  check(asprintf(&place.wal, "%s-wal", place.file) > 0);
  return place;
}

// the folder has to be empty by then, so nothing else may be left on the disk
static void leave_(struct place* place)
{
  check(unlink(place->file) == 0);
  check(rmdir(place->folder) == 0);
  free(place->file);
  free(place->wal);
}

static struct history open_(const struct place* place)
{
  struct history history;
  check(history_open(&history, place->file) == SQLITE_OK);
  check(history_keep(&history, 30 * DAY) == SQLITE_OK);
  return history;
}

static void save_(struct history* history, struct saved_card card)
{
  if (!card.time)
    card.time = time(NULL);
  if (!card.json)
    card.json = "{\"title\":\"two\\nlines\"}";
  check(history_save(history, card) == SQLITE_OK);
}

static size_t cards_(struct history* history)
{
  char* line = NULL;
  check(history_read(history, &line) == SQLITE_OK);
  // the window reads one object a line, so there's one newline, at the end
  check(strchr(line, '\n') == line + strlen(line) - 1);
  sd_json_variant* json = NULL;
  check(sd_json_parse(line, 0, &json, NULL, NULL) >= 0);
  sd_json_variant* cards = sd_json_variant_by_key(json, "cards");
  check(cards && sd_json_variant_is_array(cards));
  const size_t count = sd_json_variant_elements(cards);
  sd_json_variant_unref(json);
  free(line);
  return count;
}

static bool contains_(const char* path, const char* text)
{
  FILE* file = fopen(path, "re");
  if (!file)
    return false;
  char bytes[1 << 16];
  bool found = false;
  size_t size;
  while ((size = fread(bytes, 1, sizeof(bytes), file)))
    found = found || memmem(bytes, size, text, strlen(text));
  check(!ferror(file));
  fclose(file);
  return found;
}

static bool on_disk_(const struct place* place, const char* text)
{
  return contains_(place->file, text) || contains_(place->wal, text);
}

static void an_empty_history_is_still_a_valid_line_(void)
{
  struct place place = place_();
  struct history history = open_(&place);
  check(cards_(&history) == 0);
  history_close(&history);
  leave_(&place);
}

static void cards_and_the_highest_id_survive_a_restart_(void)
{
  struct place place = place_();
  struct history history = open_(&place);
  save_(&history, (struct saved_card){.id = 7});
  save_(&history, (struct saved_card){.id = 41});
  history_close(&history);
  history = open_(&place);
  check(cards_(&history) == 2);
  uint32_t last = 0;
  check(history_last(&history, &last) == SQLITE_OK && last == 41);
  history_close(&history);
  leave_(&place);
}

static void an_update_replaces_its_card_(void)
{
  struct place place = place_();
  struct history history = open_(&place);
  save_(&history, (struct saved_card){.id = 1, .json = "{\"title\":\"10%\"}"});
  save_(&history, (struct saved_card){.id = 1, .json = "{\"title\":\"90%\"}"});
  char* line = NULL;
  check(history_read(&history, &line) == SQLITE_OK);
  check(!strcmp(line,
                "{\"type\":\"history\",\"cards\":[{\"title\":\"90%\"}]}\n"));
  free(line);
  history_close(&history);
  leave_(&place);
}

static void a_removed_card_leaves_the_disk_and_the_rest_stays_(void)
{
  struct place place = place_();
  struct history history = open_(&place);
  save_(&history,
        (struct saved_card){.id = 1, .json = "{\"a\":\"code 4417\"}"});
  save_(&history, (struct saved_card){.id = 2, .json = "{\"a\":\"dinner\"}"});
  check(on_disk_(&place, "code 4417"));
  check(history_remove(&history, 1) == SQLITE_OK);
  check(cards_(&history) == 1);
  check(!on_disk_(&place, "code 4417") && on_disk_(&place, "dinner"));
  history_close(&history);
  leave_(&place);
}

static void clearing_wipes_every_card_from_the_disk_(void)
{
  struct place place = place_();
  struct history history = open_(&place);
  for (uint32_t id = 1; id <= 500; id++)
    save_(&history,
          (struct saved_card){.id = id, .json = "{\"a\":\"code 4417\"}"});
  check(history_clear(&history) == SQLITE_OK);
  check(cards_(&history) == 0);
  check(!on_disk_(&place, "code 4417"));
  history_close(&history);
  leave_(&place);
}

static void old_cards_leave_by_themselves_(void)
{
  struct place place = place_();
  struct history history = open_(&place);
  const int64_t day = INT64_C(24) * 60 * 60;
  save_(&history, (struct saved_card){.id = 1, .time = time(NULL) - 31 * day});
  save_(&history, (struct saved_card){.id = 2, .time = time(NULL) - 8 * day});
  save_(&history, (struct saved_card){.id = 3});
  history_close(&history);
  history = open_(&place);
  check(cards_(&history) == 2);
  check(history_keep(&history, 7 * DAY) == SQLITE_OK);
  check(cards_(&history) == 1);
  history_close(&history);
  leave_(&place);
}

static void do_not_disturb_survives_a_clear_and_a_restart_(void)
{
  struct place place = place_();
  struct history history = open_(&place);
  char* dnd = NULL;
  check(history_load_dnd(&history, &dnd) == SQLITE_OK && !dnd);
  check(history_save_dnd(&history, "sleep") == SQLITE_OK);
  check(history_save_dnd(&history, "work") == SQLITE_OK);
  check(history_clear(&history) == SQLITE_OK);
  history_close(&history);
  history = open_(&place);
  check(history_load_dnd(&history, &dnd) == SQLITE_OK);
  check(dnd && !strcmp(dnd, "work"));
  free(dnd);
  history_close(&history);
  leave_(&place);
}

static void a_broken_file_leaves_one_in_memory_(void)
{
  struct place place = place_();
  FILE* file = fopen(place.file, "we");
  check(file && fputs("this was never a database, only some text", file) >= 0);
  check(fclose(file) == 0);
  struct history history;
  check(history_open(&history, place.file) == SQLITE_NOTADB);
  save_(&history, (struct saved_card){.id = 1});
  check(cards_(&history) == 1);
  history_close(&history);
  leave_(&place);
}

int main(void)
{
  an_empty_history_is_still_a_valid_line_();
  cards_and_the_highest_id_survive_a_restart_();
  an_update_replaces_its_card_();
  a_removed_card_leaves_the_disk_and_the_rest_stays_();
  clearing_wipes_every_card_from_the_disk_();
  old_cards_leave_by_themselves_();
  do_not_disturb_survives_a_clear_and_a_restart_();
  a_broken_file_leaves_one_in_memory_();
}
