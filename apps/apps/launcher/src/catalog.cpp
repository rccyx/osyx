#include "catalog.hpp"

#include "config/config.hpp"

#include <QChar>
#include <QPoint>
#include <QString>
#include <QStringList>
#include <QVector>
#include <Qt>
#include <QtCore/qcontainerfwd.h>
#include <QtTypes>
#include <algorithm>
#include <array>
#include <cmath>
#include <cstddef>
#include <cstdint>
#include <limits>
#include <utility>

namespace launcher {
namespace {

constexpr std::array<QRectF, PAGE_SIZE> FEATURED_TILES{
    QRectF{0, 0, 5, 2},
    QRectF{5, 0, 4, 2},
    QRectF{0, 2, 3, 2},
    QRectF{3, 2, 3, 2},
    QRectF{6, 2, 3, 2},
    QRectF{9, 0, 3, 1},
    QRectF{9, 1, 3, 1},
    QRectF{9, 2, 3, 1},
    QRectF{9, 3, 3, 1}
};

enum class Rank : std::uint8_t
{
  exact_name,
  exact_alias,
  name_prefix,
  word_prefix,
  alias_prefix,
  name_contains,
  alias_contains,
  no_match
};

struct Query
{
  QString text;
  QStringList terms;
};

Rank _rank(const App& app, const Query& query)
{
  const auto name = app.name.simplified().toCaseFolded();
  if (name == query.text) {
    return Rank::exact_name;
  }
  const auto words = name.split(QChar(' '), Qt::SkipEmptyParts);
  auto rank = Rank::no_match;
  if (name.startsWith(query.text)) {
    rank = Rank::name_prefix;
  }
  else if (std::ranges::all_of(query.terms,
                               [&words](const QString& term) {
                                 return std::ranges::any_of(
                                     words, [&term](const QString& word) {
                                       return word.startsWith(term);
                                     });
                               }))
  {
    rank = Rank::word_prefix;
  }
  else if (std::ranges::all_of(
               query.terms,
               [&name](const QString& term) { return name.contains(term); }))
  {
    rank = Rank::name_contains;
  }
  for (const auto& value : app.aliases) {
    const auto alias = value.simplified().toCaseFolded();
    if (alias == query.text) {
      return Rank::exact_alias;
    }
    if (alias.startsWith(query.text)) {
      rank = std::min(rank, Rank::alias_prefix);
    }
    else if (std::ranges::all_of(
                 query.terms,
                 [&alias](const QString& term) { return alias.contains(term); }))
    {
      rank = std::min(rank, Rank::alias_contains);
    }
  }
  return rank;
}

}

Catalog::Catalog(QVector<App> apps)
    : _apps(std::move(apps))
{
  search({});
}

void Catalog::search(const QString& query)
{
  _query = query.simplified().toCaseFolded();
  _matches.clear();
  _matches.reserve(_apps.size());
  _page = 0;
  if (!searching()) {
    for (qsizetype i = 0; i < _apps.size(); ++i) {
      _matches.push_back(i);
    }
    return;
  }
  const Query normalized{.text = _query,
                         .terms = _query.split(QChar(' '), Qt::SkipEmptyParts)};
  std::array<QVector<qsizetype>, static_cast<std::size_t>(Rank::no_match)> ranked;
  for (qsizetype i = 0; i < _apps.size(); ++i) {
    const auto rank = _rank(_apps.at(i), normalized);
    if (rank != Rank::no_match) {
      ranked.at(static_cast<std::size_t>(rank)).push_back(i);
    }
  }
  for (const auto& group : ranked) {
    _matches.append(group);
  }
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
    return FEATURED_TILES.at(static_cast<std::size_t>(index));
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
  const auto cols = featured() ? 12.0 : 3.0;
  const auto rows = featured() ? 4.0 : 3.0;
  const auto origin = tile(selected).center();
  auto best = std::numeric_limits<qreal>::infinity();
  auto next = selected;
  for (int i = 0; i < visible_count(); ++i) {
    if (i == selected) {
      continue;
    }
    const auto point = tile(i).center();
    const auto x = (point.x() - origin.x()) / cols;
    const auto y = (point.y() - origin.y()) / rows;
    const auto forward = (x * direction.x()) + (y * direction.y());
    const auto lateral = std::abs((x * direction.y()) - (y * direction.x()));
    if (forward <= 0.0001) {
      continue;
    }
    const auto score = forward + (lateral * 2.0);
    if (score < best) {
      best = score;
      next = i;
    }
  }
  return next;
}

}
