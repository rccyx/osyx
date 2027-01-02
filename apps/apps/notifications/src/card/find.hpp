#ifndef NOTIFICATIONS_CARD_FIND_HPP
#define NOTIFICATIONS_CARD_FIND_HPP

#include "card/card.hpp"

#include <QList>
#include <QtTypes>
#include <algorithm>
#include <optional>

namespace notifications {

[[nodiscard]] inline std::optional<int> find_card(const QList<Card>& cards,
                                                  quint32 id)
{
  const auto found = std::ranges::find(cards, id, &Card::id);
  if (found == cards.end()) {
    return std::nullopt;
  }
  return static_cast<int>(found - cards.begin());
}

}

#endif
