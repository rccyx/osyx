#ifndef HERALD_DECK_H
#define HERALD_DECK_H

#include "card/card.h"

#include <stddef.h>

enum
{
  MAX_CARDS = 200,
  // one noisy program can't push out everybody else
  MAX_CARDS_EACH = 50
};

// the cards whose program can still hear about them, oldest first
struct deck
{
  struct card* cards[MAX_CARDS];
  size_t count;
};

struct card* deck_find(const struct deck* deck, uint32_t id);
// the card a request updates, or NULL when it's a new one
struct card* deck_replaced(const struct deck* deck,
                           const struct request* request);
// the card that has to go before this program can add one, or NULL
struct card* deck_excess(const struct deck* deck, const char* program);
// a card whose time on screen is over, or NULL
struct card* deck_due(const struct deck* deck, instant now);
// when the next one is over, zero when all of them stay
instant deck_deadline(const struct deck* deck);

// takes the card. deck_excess has to be empty first
void deck_add(struct deck* deck, struct card* card);
// frees the card
void deck_drop(struct deck* deck, struct card* card);
#endif
