#include "deck.h"

#include <stdlib.h>
#include <string.h>

struct card* deck_find(const struct deck* deck, uint32_t id)
{
  for (size_t i = 0; i < deck->count; i++)
    if (deck->cards[i]->id == id)
      return deck->cards[i];
  return NULL;
}

struct card* deck_replaced(const struct deck* deck,
                           const struct request* request)
{
  for (size_t i = deck->count; i-- > 0;) {
    struct card* card = deck->cards[i];
    // each notify-send is a new sender, so the name has to do for those
    const bool same = !strcmp(card->sender, request->sender) ||
                      !strcmp(card->program, request->program);
    const bool tagged = *request->tag && !strcmp(card->tag, request->tag);
    if (same && (tagged || card->id == request->replaces))
      return card;
  }
  return NULL;
}

struct card* deck_excess(const struct deck* deck, const char* program)
{
  size_t count = 0;
  struct card* oldest = NULL;
  for (size_t i = 0; i < deck->count; i++) {
    if (strcmp(deck->cards[i]->program, program) != 0)
      continue;
    if (!oldest)
      oldest = deck->cards[i];
    count++;
  }
  if (count >= MAX_CARDS_EACH)
    return oldest;
  return deck->count == MAX_CARDS ? deck->cards[0] : NULL;
}

struct card* deck_due(const struct deck* deck, instant now)
{
  for (size_t i = 0; i < deck->count; i++)
    if (deck->cards[i]->deadline && deck->cards[i]->deadline <= now)
      return deck->cards[i];
  return NULL;
}

instant deck_deadline(const struct deck* deck)
{
  instant next = 0;
  for (size_t i = 0; i < deck->count; i++)
    next = earlier(next, deck->cards[i]->deadline);
  return next;
}

void deck_add(struct deck* deck, struct card* card)
{
  if (deck->count == MAX_CARDS)
    abort();
  deck->cards[deck->count++] = card;
}

void deck_drop(struct deck* deck, struct card* card)
{
  for (size_t i = 0; i < deck->count; i++) {
    if (deck->cards[i] != card)
      continue;
    deck->count--;
    for (size_t next = i; next < deck->count; next++)
      deck->cards[next] = deck->cards[next + 1];
    card_free(card);
    return;
  }
}
