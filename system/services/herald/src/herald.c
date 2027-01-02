#include "herald.h"

#include "answer.h"
#include "bus/bus.h"
#include "callback.h"
#include "drawing.h"
#include "report.h"
#include "session.h"

#include <errno.h>
#include <stdio.h>
#include <stdlib.h>
#include <string.h>
#include <sys/epoll.h>
#include <time.h>

enum
{
  // microseconds. popups can leave a moment late, and then share one wake-up
  ACCURACY = 20000
};

static void hide_(struct herald* h, struct card* card)
{
  card->deadline = 0;
  if (!card->popup)
    return;
  card->popup = false;
  hide_card(&h->window, card);
}

static void close_(struct herald* h, struct closing closing)
{
  hide_(h, closing.card);
  report("tell a program its card closed", bus_closed(h->bus, closing));
  deck_drop(&h->deck, closing.card);
}

static void arm_timer_(struct herald* h)
{
  const instant next = deck_deadline(&h->deck);
  int rc = 0;
  if (next)
    rc = sd_event_source_set_time(h->timer, (uint64_t)next * 1000);
  if (rc >= 0)
    rc = sd_event_source_set_enabled(h->timer,
                                     next ? SD_EVENT_ONESHOT : SD_EVENT_OFF);
  report("set the timer", rc);
}

static int time_is_up_(sd_event_source* source, uint64_t due, void* data)
{
  (void)source;
  (void)due;
  struct herald* h = data;
  const instant now = monotonic_ms();
  struct card* card;
  while ((card = deck_due(&h->deck, now))) {
    // it leaves the screen but stays open, so a click in the center still
    // reaches its program. nobody can click a transient one later
    if (card->transient)
      close_(h, (struct closing){card, EXPIRED});
    else
      hide_(h, card);
  }
  arm_timer_(h);
  return HANDLED;
}

static void window_lost_(void* data)
{
  struct herald* h = data;
  const instant now = monotonic_ms();
  // a card that crashed the window must not come back to do it again
  for (size_t i = 0; i < h->deck.count; i++) {
    struct card* card = h->deck.cards[i];
    card->popup = false;
    card->deadline = card->transient ? now : 0;
  }
  arm_timer_(h);
}

static void window_said_(void* data, const char* line)
{
  answer(data, line);
}

static instant leaves_at_(const struct herald* h, const struct card* card)
{
  const instant length =
      card_lifetime(card, (instant)h->options.show_for * 1000);
  return length ? monotonic_ms() + length : 0;
}

static uint32_t next_id_(struct herald* h)
{
  do {
    h->last++;
    // the standard keeps zero for "a new card"
  } while (!h->last || deck_find(&h->deck, h->last));
  return h->last;
}

static void add_(struct herald* h, struct card* card)
{
  struct card* excess;
  while ((excess = deck_excess(&h->deck, card->program)))
    close_(h, (struct closing){excess, EXPIRED});
  deck_add(&h->deck, card);
}

static void save_(struct herald* h, struct drawing drawing)
{
  const struct card* card = drawing.card;
  char* json = NULL;
  const int rc = sd_json_variant_format(drawing.json, 0, &json);
  if (rc >= 0)
    history_report("save a card",
                   history_save(&h->history, (struct saved_card){
                                                 card->id, card->time, json}));
  report("save a card", rc);
  free(json);
}

static void show_(struct herald* h, struct card* card)
{
  card->popup = h->settings.enabled &&
                dnd_allows((struct dnd){&h->options.dnd, h->dnd}, card);
  if (card->popup)
    card->deadline = leaves_at_(h, card);
  else if (card->transient)
    // it can't be seen now or later, and closes once its program got the ID
    card->deadline = monotonic_ms();
  arm_timer_(h);
  if (!card->popup && card->transient)
    return;
  struct drawing drawing = {.card = card};
  const int rc = card_json(card, &drawing.json);
  report("describe a card", rc);
  if (rc < 0)
    return;
  if (!card->transient)
    save_(h, drawing);
  draw_card(&h->window, drawing);
  sd_json_variant_unref(drawing.json);
}

struct card* herald_receive(struct herald* herald,
                            const struct request* request)
{
  struct card* card = card_make(request);
  if (!card)
    return NULL;
  struct card* old = deck_replaced(&herald->deck, request);
  card->id = old ? old->id : next_id_(herald);
  if (old)
    deck_drop(&herald->deck, old);
  add_(herald, card);
  if (pixels_valid(&request->pixels))
    report("save a picture",
           picture_save(&card->picture,
                        (struct picture_source){&request->pixels,
                                                herald->places.pictures,
                                                card->id}));
  show_(herald, card);
  return card;
}

void herald_recall(struct herald* herald, struct card* card)
{
  close_(herald, (struct closing){card, RECALLED});
  arm_timer_(herald);
}

void herald_remove(struct herald* herald, uint32_t id)
{
  // cards from before a restart are only in the history, nobody listens
  struct card* card = deck_find(&herald->deck, id);
  if (card)
    close_(herald, (struct closing){card, DISMISSED});
  history_report("remove a card", history_remove(&herald->history, id));
  arm_timer_(herald);
}

void herald_click(struct herald* herald, struct click click)
{
  const struct card* card = deck_find(&herald->deck, click.id);
  if (card && card->clickable)
    report("tell a program about a click",
           bus_clicked(herald->bus, (struct press){card, click.token}));
  herald_remove(herald, click.id);
}

void herald_hover(struct herald* herald, struct hover hover)
{
  struct card* card = deck_find(&herald->deck, hover.id);
  if (!card || !card->popup)
    return;
  card->deadline = hover.inside ? 0 : leaves_at_(herald, card);
  arm_timer_(herald);
}

void herald_clear(struct herald* herald)
{
  while (herald->deck.count)
    close_(herald, (struct closing){herald->deck.cards[0], DISMISSED});
  history_report("clear everything", history_clear(&herald->history));
  arm_timer_(herald);
}

void herald_send_history(struct herald* herald)
{
  char* line = NULL;
  const int rc = history_read(&herald->history, &line);
  if (rc == SQLITE_OK)
    window_send(&herald->window, line);
  history_report("show the history", rc);
  free(line);
}

void herald_disturb(struct herald* herald, const char* dnd)
{
  stpcpy(herald->dnd, dnd);
  history_report("remember Do Not Disturb",
                 history_save_dnd(&herald->history, dnd));
}

// the other services complain through notify-send, herald can't wait for
// itself. the same tag, so one broken file is one card
static void complain_(struct herald* h, struct settings_status status)
{
  settings_log("herald", status);
  if (!status.problem)
    return;
  char tag[64];
  snprintf(tag, sizeof(tag), "osyx.settings.%s", status.where);
  const struct request request = {.sender = "",
                                  .program = "settings",
                                  .icon = "",
                                  .title = "settings",
                                  .body = status.problem,
                                  .tag = tag,
                                  .timeout = 10000};
  if (!herald_receive(h, &request))
    report("complain about the settings", -ENOMEM);
  free(status.problem);
}

static int settings_saved_(sd_event_source* source, int fd, uint32_t events,
                           void* data)
{
  (void)source;
  (void)fd;
  (void)events;
  struct herald* h = data;
  complain_(h, settings_refresh(&h->settings));
  if (h->settings.changed)
    history_report("throw out old cards",
                   history_keep(&h->history, h->options.keep_for));
  return HANDLED;
}

static int open_loop_(struct herald* h)
{
  int rc = sd_event_default(&h->event);
  if (rc >= 0)
    rc = sd_event_set_signal_exit(h->event, true);
  if (rc >= 0)
    rc = sd_event_add_time(h->event, &h->timer, CLOCK_MONOTONIC, 0, ACCURACY,
                           time_is_up_, h);
  if (rc >= 0)
    rc = sd_event_source_set_enabled(h->timer, SD_EVENT_OFF);
  return rc;
}

static void open_history_(struct herald* h)
{
  char* path = NULL;
  if (asprintf(&path, "%s/history.db", h->places.state) < 0) {
    report("find the history", -ENOMEM);
    path = NULL;
  }
  // a broken file can't be the reason nobody gets notifications
  history_report("start, so cards are only kept until it stops",
                 history_open(&h->history, path ? path : ":memory:"));
  free(path);
}

static void remember_(struct herald* h)
{
  history_report("throw out old cards",
                 history_keep(&h->history, h->options.keep_for));
  history_report("find the last card", history_last(&h->history, &h->last));
  char* dnd = NULL;
  history_report("remember Do Not Disturb",
                 history_load_dnd(&h->history, &dnd));
  const bool fits = dnd && strlen(dnd) < sizeof(h->dnd);
  stpcpy(h->dnd, fits ? dnd : DND_OFF);
  free(dnd);
}

int herald_open(struct herald* herald, struct places places)
{
  *herald = (struct herald){.places = places,
                            .window = {.line = -1},
                            .settings = {.watch = -1}};
  int rc = open_loop_(herald);
  if (rc >= 0)
    rc = bus_open(herald);
  if (rc < 0)
    return rc;
  const struct settings_status settings =
      settings_open(&herald->settings, herald_section(&herald->options));
  if (herald->settings.watch >= 0)
    report("watch the settings",
           sd_event_add_io(herald->event, &herald->settings_saved,
                           herald->settings.watch, EPOLLIN, settings_saved_,
                           herald));
  open_history_(herald);
  remember_(herald);
  // after the bus, so a name that's taken never puts a window on the screen
  window_open(&herald->window, (struct window_setup){.event = herald->event,
                                                     .program = places.window,
                                                     .heard = window_said_,
                                                     .lost = window_lost_,
                                                     .data = herald});
  complain_(herald, settings);
  return rc;
}

void herald_close(struct herald* herald)
{
  window_close(&herald->window);
  while (herald->deck.count)
    deck_drop(&herald->deck, herald->deck.cards[0]);
  history_close(&herald->history);
  sd_event_source_disable_unref(herald->settings_saved);
  settings_close(&herald->settings);
  sd_event_source_disable_unref(herald->timer);
  sd_bus_flush_close_unref(herald->bus);
  sd_event_unref(herald->event);
}
