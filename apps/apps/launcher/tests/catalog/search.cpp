#include "catalog/catalog.hpp"
#include "config/config.hpp"
#include "harness/check.hpp"

#include <QString>
#include <QStringList>
#include <QVector>

namespace {
using launcher::Catalog;

QStringList _names(const Catalog& catalog)
{
  QStringList names;
  for (int i = 0; i < catalog.visible_count(); ++i) {
    names.push_back(catalog.at(i)->name);
  }
  return names;
}

void prefix_matches_come_before_substrings()
{
  Catalog catalog({
      {"Figma",        "figma",        {"true"}, {}},
      {"Gmail Backup", "gmail-backup", {"true"}, {}},
      {"Gmail",        "gmail",        {"true"}, {}}
  });
  catalog.search("gma");
  check(_names(catalog) == QStringList{"Gmail Backup", "Gmail", "Figma"});
}

void exact_name_comes_before_a_longer_one()
{
  Catalog catalog({
      {"Gmail Backup", "gmail-backup", {"true"}, {}},
      {"Gmail",        "gmail",        {"true"}, {}}
  });
  catalog.search("gmail");
  check(_names(catalog) == QStringList{"Gmail", "Gmail Backup"});
}

void word_prefix_comes_before_an_alias_prefix()
{
  Catalog catalog({
      {"Gmail",      "gmail",      {"true"}, {"mailbox"}},
      {"Apple Mail", "apple-mail", {"true"}, {}         }
  });
  catalog.search("mail");
  check(_names(catalog) == QStringList{"Apple Mail", "Gmail"});
}

void alias_finds_its_app_in_any_case()
{
  Catalog catalog({
      {"ChatGPT", "chatgpt", {"true"}, {"cc"}},
      {"Figma",   "figma",   {"true"}, {}    }
  });
  catalog.search("CC");
  check(_names(catalog) == QStringList{"ChatGPT"});
}

void words_match_in_any_order_and_spacing()
{
  Catalog catalog({
      {"Google Calendar", "google-calendar", {"true"}, {}},
      {"Google Maps",     "google-maps",     {"true"}, {}}
  });
  catalog.search("  cal\tGOO ");
  check(_names(catalog) == QStringList{"Google Calendar"});
}

void search_covers_every_page_and_starts_on_the_first()
{
  QVector<launcher::App> apps;
  for (int i = 1; i <= 100; ++i) {
    apps.push_back({QString("App %1").arg(i), "app", {"true"}, {}});
  }
  Catalog catalog(apps);
  catalog.set_page(9);
  catalog.search("app 22");
  check(catalog.page() == 0 && _names(catalog) == QStringList{"App 22"});
}

void search_without_a_match_is_empty()
{
  Catalog catalog({
      {"Figma", "figma", {"true"}, {}}
  });
  catalog.search("absent");
  check(catalog.count() == 0 && catalog.at(0) == nullptr);
}

void blank_search_shows_the_featured_page_again()
{
  Catalog catalog({
      {"Figma", "figma", {"true"}, {}},
      {"Gmail", "gmail", {"true"}, {}}
  });
  catalog.search("gmail");
  catalog.search(" \t ");
  check(catalog.featured() && catalog.count() == 2);
}
}

int main()
{
  prefix_matches_come_before_substrings();
  exact_name_comes_before_a_longer_one();
  word_prefix_comes_before_an_alias_prefix();
  alias_finds_its_app_in_any_case();
  words_match_in_any_order_and_spacing();
  search_covers_every_page_and_starts_on_the_first();
  search_without_a_match_is_empty();
  blank_search_shows_the_featured_page_again();
}
