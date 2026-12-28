#include "catalog/catalog.hpp"
#include "config/config.hpp"
#include "harness/check.hpp"

#include <QString>
#include <QVector>
#include <QtTypes>

namespace {
using launcher::Catalog;

QVector<launcher::App> _apps(int count)
{
  QVector<launcher::App> apps;
  for (int i = 0; i < count; ++i) {
    apps.push_back({QString("App %1").arg(i + 1), "app", {"true"}, {}});
  }
  return apps;
}

void last_page_holds_what_is_left()
{
  Catalog catalog(_apps(22));
  catalog.set_page(2);
  check(catalog.pages() == 3 && catalog.visible_count() == 4);
  check(catalog.at(3)->name == "App 22" && catalog.at(4) == nullptr);
}

void page_numbers_out_of_range_stop_at_the_ends()
{
  Catalog catalog(_apps(22));
  catalog.set_page(1000);
  check(catalog.page() == 2);
  catalog.set_page(-1);
  check(catalog.page() == 0);
}

void featured_tiles_cover_the_first_page_without_overlapping()
{
  const Catalog catalog(_apps(22));
  qreal area = 0;
  for (int i = 0; i < catalog.visible_count(); ++i) {
    area += catalog.tile(i).width() * catalog.tile(i).height();
    for (int j = i + 1; j < catalog.visible_count(); ++j) {
      check(!catalog.tile(i).intersects(catalog.tile(j)));
    }
  }
  check(area == 48);
}

void later_pages_use_equal_tiles()
{
  Catalog catalog(_apps(22));
  catalog.set_page(1);
  check(!catalog.featured());
  for (int i = 0; i < catalog.visible_count(); ++i) {
    check(catalog.tile(i).size() == QSizeF(1, 1));
  }
}

void empty_catalog_has_one_empty_page()
{
  const Catalog catalog({});
  check(catalog.pages() == 1 && catalog.visible_count() == 0);
}
}

int main()
{
  last_page_holds_what_is_left();
  page_numbers_out_of_range_stop_at_the_ends();
  featured_tiles_cover_the_first_page_without_overlapping();
  later_pages_use_equal_tiles();
  empty_catalog_has_one_empty_page();
}
