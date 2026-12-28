#include "catalog/search.hpp"

#include "config/config.hpp"

#include <QChar>
#include <QString>
#include <QStringList>
#include <QVector>
#include <Qt>
#include <QtTypes>
#include <algorithm>
#include <array>
#include <cstddef>
#include <cstdint>
#include <numeric>

namespace launcher {
namespace {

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

Rank _name_rank(const App& app, const Query& query)
{
  const auto name = app.name.simplified().toCaseFolded();
  if (name == query.text) {
    return Rank::exact_name;
  }
  if (name.startsWith(query.text)) {
    return Rank::name_prefix;
  }
  const auto words = name.split(QChar(' '), Qt::SkipEmptyParts);
  const auto starts_a_word = [&words](const QString& term) {
    return std::ranges::any_of(
        words, [&term](const QString& word) { return word.startsWith(term); });
  };
  if (std::ranges::all_of(query.terms, starts_a_word)) {
    return Rank::word_prefix;
  }
  const auto in_name = [&name](const QString& term) {
    return name.contains(term);
  };
  return std::ranges::all_of(query.terms, in_name) ? Rank::name_contains
                                                   : Rank::no_match;
}

Rank _alias_rank(const QString& value, const Query& query)
{
  const auto alias = value.simplified().toCaseFolded();
  if (alias == query.text) {
    return Rank::exact_alias;
  }
  if (alias.startsWith(query.text)) {
    return Rank::alias_prefix;
  }
  const auto in_alias = [&alias](const QString& term) {
    return alias.contains(term);
  };
  return std::ranges::all_of(query.terms, in_alias) ? Rank::alias_contains
                                                    : Rank::no_match;
}

Rank _rank(const App& app, const Query& query)
{
  auto rank = _name_rank(app, query);
  for (const auto& alias : app.aliases) {
    rank = std::min(rank, _alias_rank(alias, query));
  }
  return rank;
}

}

QVector<qsizetype> matches(const QVector<App>& apps, const QString& query)
{
  if (query.isEmpty()) {
    QVector<qsizetype> all(apps.size());
    std::iota(all.begin(), all.end(), 0);
    return all;
  }
  const Query normalized{.text = query,
                         .terms = query.split(QChar(' '), Qt::SkipEmptyParts)};
  std::array<QVector<qsizetype>, static_cast<std::size_t>(Rank::no_match)> ranked;
  for (qsizetype i = 0; i < apps.size(); ++i) {
    const auto rank = _rank(apps.at(i), normalized);
    if (rank != Rank::no_match) {
      ranked.at(static_cast<std::size_t>(rank)).push_back(i);
    }
  }
  QVector<qsizetype> found;
  for (const auto& group : ranked) {
    found.append(group);
  }
  return found;
}

}
