#include "card/text.h"

#include "check.h"

#include <string.h>

static void becomes_(const char* text, const char* expected)
{
  char* clean = clean_text(text, (struct shape){BODY_LETTERS, true});
  check(clean && !strcmp(clean, expected));
  free(clean);
}

static void markup_goes_and_its_text_stays_(void)
{
  becomes_("<b>Build</b> done, <a href=\"file:///etc/passwd\">open</a>",
           "Build done, open");
  becomes_("<img src=\"http://10.0.0.1/track.png\"/>paid", "paid");
}

static void comparisons_and_code_are_not_markup_(void)
{
  becomes_("12 < 40 && 40 > 12", "12 < 40 && 40 > 12");
  becomes_("std::vector<int> <body> <b", "std::vector<int> <body> <b");
}

static void entities_are_decoded_only_once_(void)
{
  becomes_("Tom &amp; Jerry &lt;3", "Tom & Jerry <3");
  becomes_("&amp;lt;b&amp;gt; &unknown; &", "&lt;b&gt; &unknown; &");
}

static void control_characters_cannot_break_the_line_(void)
{
  char* title =
      clean_text("one\ntwo\x1b[31m", (struct shape){.letters = TITLE_LETTERS});
  check(title && !strcmp(title, "one two [31m"));
  free(title);
}

static void a_cut_never_splits_a_letter_(void)
{
  char* clean = clean_text("\u00e9\u00e9\u00e9", (struct shape){.letters = 2});
  check(clean && !strcmp(clean, "\u00e9\u00e9"));
  free(clean);
}

static void huge_text_stops_at_the_limit_(void)
{
  enum
  {
    SIZE = 1 << 20
  };
  char* text = malloc(SIZE + 1);
  check(text);
  // these are only ever the middle of a letter, so no letter is counted
  for (size_t i = 0; i < SIZE; i++)
    text[i] = '\x80';
  text[SIZE] = 0;
  char* clean = clean_text(text, (struct shape){BODY_LETTERS, true});
  check(clean && strlen(clean) == BODY_LETTERS * 4);
  free(clean);
  free(text);
}

static void a_browser_names_its_site_above_the_message_(void)
{
  char body[] = "mail.google.com\n\nInvoice 2041 is ready";
  char* site;
  check(split_site(body, &site) == 0);
  check(site && !strcmp(site, "mail.google.com"));
  check(!strcmp(body, "Invoice 2041 is ready"));
  free(site);
}

static void ordinary_first_lines_are_not_sites_(void)
{
  char* bodies[] = {"Hello.\n\nHow are you", "12\n\nnew mails",
                    "example.com is down", "", "\n\n"};
  for (size_t i = 0; i < sizeof(bodies) / sizeof(*bodies); i++) {
    char* body = strdup(bodies[i]);
    char* site;
    check(body && split_site(body, &site) == 0);
    check(!site && !strcmp(body, bodies[i]));
    free(body);
  }
}

int main(void)
{
  markup_goes_and_its_text_stays_();
  comparisons_and_code_are_not_markup_();
  entities_are_decoded_only_once_();
  control_characters_cannot_break_the_line_();
  a_cut_never_splits_a_letter_();
  huge_text_stops_at_the_limit_();
  a_browser_names_its_site_above_the_message_();
  ordinary_first_lines_are_not_sites_();
}
