#ifndef NOTIFICATIONS_CENTER_STACK_HPP
#define NOTIFICATIONS_CENTER_STACK_HPP

#include "card/card.hpp"

#include <QDateTime>
#include <QList>

namespace notifications {

struct Stack
{
  QList<Card> cards;
  bool open{false};

  [[nodiscard]] bool folded() const;
};

[[nodiscard]] bool share_stack(const Card& newer, const Card& oldest,
                               const QDateTime& now);
[[nodiscard]] QList<Stack> stack_up(const QList<Card>& newest_first,
                                    const QDateTime& now);

}

#endif
