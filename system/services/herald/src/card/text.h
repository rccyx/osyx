#ifndef HERALD_CARD_TEXT_H
#define HERALD_CARD_TEXT_H

#include <stdbool.h>
#include <stddef.h>

enum
{
  NAME_LETTERS = 60,
  TITLE_LETTERS = 200,
  BODY_LETTERS = 2000
};

struct shape
{
  // at most BODY_LETTERS
  size_t letters;
  bool lines;
};

// a copy without markup or control characters, or NULL without memory
char* clean_text(const char* text, struct shape shape);

// moves the website a browser puts above the message out of the body. site is
// NULL when there's none
__attribute__((warn_unused_result)) int split_site(char* body, char** site);
#endif
