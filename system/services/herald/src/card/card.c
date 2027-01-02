#include "card/card.h"

#include "card/text.h"

#include <stdlib.h>
#include <string.h>
#include <time.h>

enum
{
  MAX_BYTES = 4096
};

static bool copy_text_(struct card* card, const struct request* request)
{
  // scripts often run notify-send without a name, their title says who it is
  const bool nameless =
      !*request->program || !strcmp(request->program, "notify-send");
  card->app = clean_text(nameless ? request->title : request->program,
                         (struct shape){.letters = NAME_LETTERS});
  card->title =
      clean_text(request->title, (struct shape){.letters = TITLE_LETTERS});
  card->body = clean_text(request->body, (struct shape){BODY_LETTERS, true});
  return card->app && card->title && card->body &&
         split_site(card->body, &card->site) >= 0;
}

static bool copy_names_(struct card* card, const struct request* request)
{
  card->sender = strdup(request->sender);
  card->program = strndup(request->program, MAX_BYTES);
  card->icon = strdup(strlen(request->icon) < MAX_BYTES ? request->icon : "");
  card->tag = strndup(request->tag, MAX_BYTES);
  return card->sender && card->program && card->icon && card->tag;
}

struct card* card_make(const struct request* request)
{
  struct card* card = calloc(1, sizeof(*card));
  if (!card)
    return NULL;
  if (!copy_text_(card, request) || !copy_names_(card, request)) {
    card_free(card);
    return NULL;
  }
  card->time = time(NULL);
  card->timeout = request->timeout;
  card->progress = request->progress;
  card->measured = request->measured;
  card->urgent = request->urgent;
  card->transient = request->transient;
  card->clickable = request->clickable;
  return card;
}

void card_free(struct card* card)
{
  if (!card)
    return;
  picture_drop(&card->picture);
  free(card->sender);
  free(card->program);
  free(card->app);
  free(card->title);
  free(card->body);
  free(card->icon);
  free(card->site);
  free(card->tag);
  free(card);
}

instant card_lifetime(const struct card* card, instant usual)
{
  // the standard says zero stays, and anything negative is up to us
  if (card->timeout >= 0)
    return card->timeout;
  return card->urgent ? 0 : usual;
}

int card_json(const struct card* card, sd_json_variant** json)
{
  return sd_json_buildo(
      json, SD_JSON_BUILD_PAIR_UNSIGNED("id", card->id),
      SD_JSON_BUILD_PAIR_INTEGER("time", card->time),
      SD_JSON_BUILD_PAIR_STRING("app", card->app),
      SD_JSON_BUILD_PAIR_STRING("title", card->title),
      SD_JSON_BUILD_PAIR_STRING("body", card->body),
      SD_JSON_BUILD_PAIR_STRING("icon", card->icon),
      SD_JSON_BUILD_PAIR_BOOLEAN("urgent", card->urgent),
      SD_JSON_BUILD_PAIR_CONDITION(card->site != NULL, "site",
                                   SD_JSON_BUILD_STRING(card->site)),
      SD_JSON_BUILD_PAIR_CONDITION(card->measured, "progress",
                                   SD_JSON_BUILD_UNSIGNED(card->progress)));
}
