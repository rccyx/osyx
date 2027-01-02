#include "check.h"
#include "desktop.h"

static void wait_starts_(const struct desktop* desktop, unsigned starts)
{
  for (int waited = 0; times_told(desktop, "started") < starts; waited++) {
    check(waited < 500);
    usleep(10000);
  }
}

static void the_history_outlives_a_restart_and_ids_go_on_(char* herald)
{
  struct desktop desktop = open_desktop(herald);
  struct program program;
  open_program(&program);
  const struct sample sample = {.name = "chat", .title = "Ana", .body = ""};
  const uint32_t before = send_card(&program, sample);
  stop_herald(&desktop);
  start_herald(&desktop);
  check(send_card(&program, sample) == before + 1);
  toggle_center(&program);
  check(told(&desktop, "{\"type\":\"center\"}"));
  say(&desktop, "{\"type\":\"history\"}");
  check(told(&desktop, "{\"type\":\"history\",\"cards\":[{\"id\":1,"));
  close_program(&program);
  close_desktop(&desktop);
}

static void a_removed_card_leaves_the_disk_(char* herald)
{
  struct desktop desktop = open_desktop(herald);
  struct program program;
  open_program(&program);
  const uint32_t id = send_card(
      &program, (struct sample){.name = "chat", .title = "Ana", .body = ""});
  check(saved(&desktop, "Ana"));
  char* remove = NULL;
  check(asprintf(&remove, "{\"type\":\"remove\",\"id\":%u}", id) > 0);
  say(&desktop, remove);
  free(remove);
  // the history is asked for next, so the answer comes after the removal
  say(&desktop, "{\"type\":\"history\"}");
  check(told(&desktop, "{\"type\":\"history\",\"cards\":[]}"));
  check(!saved(&desktop, "Ana"));
  check(heard_close(&program, id) && program.reason == 2);
  close_program(&program);
  close_desktop(&desktop);
}

static void nonsense_from_the_window_changes_nothing_(char* herald)
{
  struct desktop desktop = open_desktop(herald);
  say(&desktop, "not json");
  say(&desktop, "{\"type\":\"format disk\"}");
  say(&desktop, "{\"type\":\"click\",\"id\":-1}");
  say(&desktop, "{\"type\":\"click\",\"id\":999}");
  say(&desktop, "{\"type\":\"history\"}");
  check(told(&desktop, "\"cards\":[]"));
  check(times_told(&desktop, "started") == 1);
  close_desktop(&desktop);
}

static void a_dead_window_comes_back_without_its_cards_(char* herald)
{
  struct desktop desktop = open_desktop(herald);
  struct program program;
  open_program(&program);
  send_card(&program,
            (struct sample){.name = "chat", .title = "Ana", .body = ""});
  check(told(&desktop, "Ana"));
  say(&desktop, "die");
  wait_starts_(&desktop, 2);
  send_card(&program,
            (struct sample){.name = "chat", .title = "Tom", .body = ""});
  check(told(&desktop, "Tom"));
  check(times_told(&desktop, "Ana") == 1);
  close_program(&program);
  close_desktop(&desktop);
}

static void three_crashes_stop_it_until_the_center_opens_(char* herald)
{
  struct desktop desktop = open_desktop(herald);
  struct program program;
  open_program(&program);
  for (unsigned crash = 1; crash <= 3; crash++) {
    wait_starts_(&desktop, crash);
    say(&desktop, "die");
  }
  usleep(500000);
  check(times_told(&desktop, "started") == 3);
  send_card(&program,
            (struct sample){.name = "chat", .title = "Ana", .body = ""});
  check(saved(&desktop, "Ana"));
  toggle_center(&program);
  wait_starts_(&desktop, 4);
  check(told(&desktop, "{\"type\":\"center\"}"));
  close_program(&program);
  close_desktop(&desktop);
}

int main(int argc, char** argv)
{
  become_window();
  check(argc == 2);
  the_history_outlives_a_restart_and_ids_go_on_(argv[1]);
  a_removed_card_leaves_the_disk_(argv[1]);
  nonsense_from_the_window_changes_nothing_(argv[1]);
  a_dead_window_comes_back_without_its_cards_(argv[1]);
  three_crashes_stop_it_until_the_center_opens_(argv[1]);
}
