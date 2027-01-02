#include "check.h"
#include "desktop.h"

#include <errno.h>

static void a_card_reaches_the_window_without_markup_(char* herald)
{
  struct desktop desktop = open_desktop(herald);
  struct program mail;
  open_program(&mail);
  send_card(&mail, (struct sample){.name = "Thunderbird",
                                   .title = "R\u00e9sum\u00e9 <b>final</b>",
                                   .body = "mail.google.com\n\nTom &amp; Ana"});
  check(told(&desktop, "\"title\":\"R\u00e9sum\u00e9 final\""));
  check(told(&desktop, "\"body\":\"Tom & Ana\""));
  check(told(&desktop, "\"site\":\"mail.google.com\""));
  check(told(&desktop, "\"popup\":true"));
  check(told(&desktop, "\"stays\":true"));
  close_program(&mail);
  close_desktop(&desktop);
}

static void an_update_keeps_the_id_even_from_a_new_connection_(char* herald)
{
  struct desktop desktop = open_desktop(herald);
  struct program first, second;
  open_program(&first);
  open_program(&second);
  struct sample sample = {.name = "backup", .title = "10%", .body = ""};
  const uint32_t id = send_card(&first, sample);
  sample.title = "90%";
  sample.replaces = id;
  check(send_card(&second, sample) == id);
  check(told(&desktop, "\"title\":\"90%\""));
  close_program(&second);
  close_program(&first);
  close_desktop(&desktop);
}

static void strangers_cannot_touch_a_card_(char* herald)
{
  struct desktop desktop = open_desktop(herald);
  struct program bank, stranger;
  open_program(&bank);
  open_program(&stranger);
  const uint32_t id = send_card(
      &bank, (struct sample){.name = "bank", .title = "Paid", .body = ""});
  check(send_card(&stranger, (struct sample){.name = "game",
                                             .title = "Not paid",
                                             .body = "",
                                             .replaces = id}) != id);
  check(recall(&stranger, id) == -EACCES);
  check(!times_told(&desktop, "\"type\":\"hide\""));
  check(recall(&bank, id) >= 0);
  check(heard_close(&bank, id) && bank.reason == 3);
  check(told(&desktop, "\"type\":\"hide\""));
  close_program(&stranger);
  close_program(&bank);
  close_desktop(&desktop);
}

static void a_click_only_reaches_its_program_and_erases_the_card_(char* herald)
{
  struct desktop desktop = open_desktop(herald);
  struct program chat, stranger;
  open_program(&chat);
  open_program(&stranger);
  const uint32_t id = send_card(
      &chat, (struct sample){.name = "chat", .title = "Ana", .body = "hey"});
  char* click = NULL;
  check(asprintf(&click, "{\"type\":\"click\",\"id\":%u}", id) > 0);
  say(&desktop, click);
  free(click);
  check(heard_close(&chat, id));
  check(chat.clicked == id && chat.reason == 2);
  check(!heard_close(&stranger, id) && !stranger.clicked);
  check(!saved(&desktop, "\"title\":\"Ana\""));
  close_program(&stranger);
  close_program(&chat);
  close_desktop(&desktop);
}

static void a_card_can_be_clicked_after_it_left_the_screen_(char* herald)
{
  struct desktop desktop = open_desktop(herald);
  struct program chat;
  open_program(&chat);
  const uint32_t id = send_card(&chat, (struct sample){.name = "chat",
                                                       .title = "Ana",
                                                       .body = "",
                                                       .timeout = 30});
  check(told(&desktop, "\"stays\":false"));
  check(told(&desktop, "\"type\":\"hide\""));
  check(!heard_close(&chat, id));
  char* click = NULL;
  check(asprintf(&click, "{\"type\":\"click\",\"id\":%u}", id) > 0);
  say(&desktop, click);
  free(click);
  check(heard_close(&chat, id) && chat.clicked == id);
  close_program(&chat);
  close_desktop(&desktop);
}

static void private_cards_are_never_written_down_(char* herald)
{
  struct desktop desktop = open_desktop(herald);
  struct program program;
  open_program(&program);
  const uint32_t id = send_card(&program, (struct sample){.name = "bank",
                                                          .title = "Code 4417",
                                                          .body = "",
                                                          .transient = true,
                                                          .timeout = 30});
  check(heard_close(&program, id) && program.reason == 1);
  close_program(&program);
  stop_herald(&desktop);
  check(!saved(&desktop, "4417"));
  start_herald(&desktop);
  close_desktop(&desktop);
}

static void one_noisy_program_cannot_push_out_the_others_(char* herald)
{
  struct desktop desktop = open_desktop(herald);
  struct program chat, noisy;
  open_program(&chat);
  open_program(&noisy);
  const uint32_t id = send_card(
      &chat, (struct sample){.name = "chat", .title = "Ana", .body = ""});
  const struct sample spam = {.name = "noisy", .title = "again", .body = ""};
  const uint32_t first = send_card(&noisy, spam);
  for (int i = 0; i < 300; i++)
    send_card(&noisy, spam);
  check(heard_close(&noisy, first));
  check(!heard_close(&chat, id));
  close_program(&noisy);
  close_program(&chat);
  close_desktop(&desktop);
}

static void lies_about_a_picture_only_lose_the_picture_(char* herald)
{
  struct desktop desktop = open_desktop(herald);
  struct program program;
  open_program(&program);
  check(sd_bus_call_method(
            program.bus, "org.freedesktop.Notifications",
            "/org/freedesktop/Notifications", "org.freedesktop.Notifications",
            "Notify", NULL, NULL, "susssasa{sv}i", "evil", 0, "", "Look", "", 0,
            2, "image-data", "(iiibiiay)", INT32_MAX, INT32_MAX, INT32_MAX, 1,
            8, 4, 4, 1, 2, 3, 4, "urgency", "s", "very", -1) >= 0);
  check(told(&desktop, "\"title\":\"Look\""));
  check(!times_told(&desktop, "\"picture\""));
  close_program(&program);
  close_desktop(&desktop);
}

int main(int argc, char** argv)
{
  become_window();
  check(argc == 2);
  a_card_reaches_the_window_without_markup_(argv[1]);
  an_update_keeps_the_id_even_from_a_new_connection_(argv[1]);
  strangers_cannot_touch_a_card_(argv[1]);
  a_click_only_reaches_its_program_and_erases_the_card_(argv[1]);
  a_card_can_be_clicked_after_it_left_the_screen_(argv[1]);
  private_cards_are_never_written_down_(argv[1]);
  one_noisy_program_cannot_push_out_the_others_(argv[1]);
  lies_about_a_picture_only_lose_the_picture_(argv[1]);
}
