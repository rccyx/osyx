#include "check.h"
#include "desktop.h"

#include <errno.h>

static void work_hides_other_apps_but_never_what_is_urgent_(char* herald)
{
  struct desktop desktop = open_desktop(herald);
  struct program program;
  open_program(&program);
  check(set_dnd(&program, "work") >= 0);
  send_card(&program,
            (struct sample){.name = "chat", .title = "Ana", .body = ""});
  check(told(&desktop, "\"popup\":false"));
  check(!times_told(&desktop, "\"popup\":true"));
  // it still waits in the center
  check(saved(&desktop, "Ana"));
  send_card(&program,
            (struct sample){.name = "clock", .title = "Tea", .body = ""});
  check(told(&desktop, "\"popup\":true"));
  send_card(&program, (struct sample){.name = "battery",
                                      .title = "2% left",
                                      .body = "",
                                      .urgency = 2});
  check(told(&desktop, "2% left"));
  check(times_told(&desktop, "\"popup\":true") == 2);
  close_program(&program);
  close_desktop(&desktop);
}

static void a_hidden_transient_card_closes_unseen_(char* herald)
{
  struct desktop desktop = open_desktop(herald);
  struct program program;
  open_program(&program);
  check(set_dnd(&program, "on") >= 0);
  const uint32_t id = send_card(&program, (struct sample){.name = "usb",
                                                          .title = "plugged in",
                                                          .body = "",
                                                          .transient = true});
  check(heard_close(&program, id) && program.reason == 1);
  check(!times_told(&desktop, "plugged in"));
  close_program(&program);
  close_desktop(&desktop);
}

static void it_stays_on_after_a_restart_(char* herald)
{
  struct desktop desktop = open_desktop(herald);
  struct program program;
  open_program(&program);
  check(set_dnd(&program, "sleep") >= 0);
  stop_herald(&desktop);
  start_herald(&desktop);
  send_card(&program,
            (struct sample){.name = "chat", .title = "Ana", .body = ""});
  check(told(&desktop, "\"popup\":false"));
  close_program(&program);
  close_desktop(&desktop);
}

// saving the file is all a person does, so this waits for herald to notice
static void wait_type_(const struct program* program, const char* name)
{
  for (int waited = 0; set_dnd(program, name) < 0; waited++) {
    check(waited < 500);
    usleep(10000);
  }
}

static void a_type_someone_made_works_once_the_file_is_saved_(char* herald)
{
  struct desktop desktop = open_desktop(herald);
  struct program program;
  open_program(&program);
  check(set_dnd(&program, "gym") == -EINVAL);
  configure(&desktop, "[dnd.gym]\nallow = [\"Spotify\"]\n");
  wait_type_(&program, "gym");
  send_card(&program,
            (struct sample){.name = "spotify", .title = "Song", .body = ""});
  check(told(&desktop, "\"popup\":true"));
  close_program(&program);
  close_desktop(&desktop);
}

static void a_mistake_in_the_file_is_one_card_(char* herald)
{
  struct desktop desktop = open_desktop(herald);
  configure(&desktop, "[notifications]\nshow_for = \"long\"\n");
  check(told(&desktop, "show_for has to be a time from"));
  check(times_told(&desktop, "\"app\":\"settings\"") >= 1);
  close_desktop(&desktop);
}

int main(int argc, char** argv)
{
  become_window();
  check(argc == 2);
  work_hides_other_apps_but_never_what_is_urgent_(argv[1]);
  a_hidden_transient_card_closes_unseen_(argv[1]);
  it_stays_on_after_a_restart_(argv[1]);
  a_type_someone_made_works_once_the_file_is_saved_(argv[1]);
  a_mistake_in_the_file_is_one_card_(argv[1]);
}
