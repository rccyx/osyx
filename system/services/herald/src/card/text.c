#include "card/text.h"

#include <errno.h>
#include <string.h>

struct entity
{
  const char* code;
  char letter;
};

static const struct entity ENTITIES[] = {{"&amp;", '&'},   {"&lt;", '<'},
                                         {"&gt;", '>'},    {"&quot;", '"'},
                                         {"&apos;", '\''}, {"&#39;", '\''}};

static const char* const TAGS[] = {"b", "i", "u", "a", "img"};

// only the tags of the notification standard go, so "a < b" stays readable
static const char* after_tag_(const char* text)
{
  const char* name = text + 1;
  if (*name == '/')
    name++;
  const size_t length = strspn(name, "abcdefghijklmnopqrstuvwxyz");
  const char* end = strchr(name + length, '>');
  if (!end || !strchr(" />", name[length]))
    return NULL;
  for (size_t i = 0; i < sizeof(TAGS) / sizeof(*TAGS); i++)
    if (strlen(TAGS[i]) == length && !strncmp(name, TAGS[i], length))
      return end + 1;
  return NULL;
}

static const struct entity* entity_(const char* text)
{
  for (size_t i = 0; i < sizeof(ENTITIES) / sizeof(*ENTITIES); i++)
    if (!strncmp(text, ENTITIES[i].code, strlen(ENTITIES[i].code)))
      return &ENTITIES[i];
  return NULL;
}

static bool starts_letter_(char byte)
{
  return ((unsigned char)byte & 0xC0) != 0x80;
}

static char printable_(char byte, bool lines)
{
  if (byte == '\n' && lines)
    return byte;
  return (unsigned char)byte < ' ' || byte == 0x7F ? ' ' : byte;
}

struct step
{
  // zero when a tag is skipped
  char letter;
  size_t size;
};

static struct step step_(const char* text)
{
  const char* next = *text == '<' ? after_tag_(text) : NULL;
  if (next)
    return (struct step){.size = (size_t)(next - text)};
  const struct entity* entity = *text == '&' ? entity_(text) : NULL;
  if (entity)
    return (struct step){entity->letter, strlen(entity->code)};
  return (struct step){*text, 1};
}

static size_t trimmed_(const char* text, size_t size)
{
  while (size && strchr(" \n", text[size - 1]))
    size--;
  return size;
}

char* clean_text(const char* text, struct shape shape)
{
  char clean[BODY_LETTERS * 4 + 1];
  size_t size = 0;
  size_t letters = 0;
  text += strspn(text, " \t\r\n");
  while (*text && size < sizeof(clean) - 1) {
    const struct step step = step_(text);
    // stopping at the start of a letter never leaves half of one behind
    if (step.letter && starts_letter_(*text) && letters++ == shape.letters)
      break;
    if (step.letter)
      clean[size++] = printable_(step.letter, shape.lines);
    text += step.size;
  }
  clean[trimmed_(clean, size)] = 0;
  return strdup(clean);
}

int split_site(char* body, char** site)
{
  *site = NULL;
  const size_t length = strspn(body, "abcdefghijklmnopqrstuvwxyz0123456789-.:");
  if (!length || strncmp(body + length, "\n\n", 2) != 0 ||
      !memchr(body, '.', length))
    return 0;
  *site = strndup(body, length);
  if (!*site)
    return -ENOMEM;
  const char* message = body + length + strspn(body + length, " \n");
  while ((*body++ = *message++))
    ;
  return 0;
}
