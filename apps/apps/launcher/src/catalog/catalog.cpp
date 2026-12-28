#include "catalog/catalog.hpp"

#include "catalog/grid.hpp"
#include "catalog/search.hpp"
#include "config/config.hpp"

#include <QPoint>
#include <QRectF>
#include <QSizeF>
#include <QString>
#include <QVector>
#include <QtTypes>
#include <algorithm>
#include <limits>
#include <utility>

namespace launcher {

Catalog::Catalog(QVector<App> apps)
    : _apps(std::move(apps))
{
  search({});
}

void Catalog::search(const QString& query)
{
  _query = query.simplified().toCaseFolded();
  _matches = matches(_apps, _query);
  _page = 0;
}

void Catalog::set_page(int requested)
{
  _page = std::clamp(requested, 0, pages() - 1);
}

int Catalog::count() const
{
  return static_cast<int>(_matches.size());
}
int Catalog::total() const
{
  return static_cast<int>(_apps.size());
}
int Catalog::page() const
{
  return _page;
}
int Catalog::pages() const
{
  return std::max(1, (count() / PAGE_SIZE) + (count() % PAGE_SIZE != 0));
}
int Catalog::visible_count() const
{
  return std::min(PAGE_SIZE, count() - (_page * PAGE_SIZE));
}
bool Catalog::featured() const
{
  return _page == 0 && !searching();
}
bool Catalog::searching() const
{
  return !_query.isEmpty();
}

const App* Catalog::at(int index) const
{
  if (index < 0 || index >= visible_count()) {
    return nullptr;
  }
  return &_apps.at(_matches.at((_page * PAGE_SIZE) + index));
}

QRectF Catalog::tile(int index) const
{
  if (index < 0 || index >= visible_count()) {
    return {};
  }
  if (featured()) {
    return featured_tile(index);
  }
  const int row = index / 3;
  return {static_cast<qreal>(index % 3), static_cast<qreal>(row), 1, 1};
}

int Catalog::neighbor(int selected, QPoint direction) const
{
  if (visible_count() == 0) {
    return -1;
  }
  if (selected < 0 || selected >= visible_count()) {
    return 0;
  }
  const QSizeF grid = featured() ? QSizeF(12, 4) : QSizeF(3, 3);
  const auto origin = tile(selected).center();
  auto best = std::numeric_limits<qreal>::infinity();
  auto next = selected;
  for (int i = 0; i < visible_count(); ++i) {
    const auto offset = tile(i).center() - origin;
    const auto score =
        travel({offset.x() / grid.width(), offset.y() / grid.height()}, direction);
    if (score < best) {
      best = score;
      next = i;
    }
  }
  return next;
}

}
