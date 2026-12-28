#include "catalog/catalog.hpp"
#include "config/config.hpp"
#include "harness/check.hpp"

#include <QPoint>
#include <QString>
#include <QVector>

namespace {
using launcher::Catalog;

Catalog _catalog()
{
  QVector<launcher::App> apps;
  for (int i = 1; i <= 22; ++i) {
    apps.push_back({QString("App %1").arg(i), "app", {"true"}, {}});
  }
  return Catalog(apps);
}

void first_arrow_key_selects_the_first_tile()
{
  const auto catalog = _catalog();
  check(catalog.neighbor(-1, QPoint(1, 0)) == 0);
}

void right_moves_to_the_tile_beside()
{
  const auto catalog = _catalog();
  check(catalog.neighbor(0, QPoint(1, 0)) == 1);
}

void down_moves_to_the_tile_below()
{
  auto catalog = _catalog();
  catalog.set_page(2);
  check(catalog.neighbor(0, QPoint(0, 1)) == 3);
}

void edge_of_a_half_full_page_stays_put()
{
  auto catalog = _catalog();
  catalog.set_page(2);
  check(catalog.neighbor(3, QPoint(0, 1)) == 3);
  check(catalog.neighbor(2, QPoint(1, 0)) == 2);
}

void empty_results_have_nothing_to_select()
{
  auto catalog = _catalog();
  catalog.search("absent");
  check(catalog.neighbor(-1, QPoint(1, 0)) == -1);
}
}

int main()
{
  first_arrow_key_selects_the_first_tile();
  right_moves_to_the_tile_beside();
  down_moves_to_the_tile_below();
  edge_of_a_half_full_page_stays_put();
  empty_results_have_nothing_to_select();
}
