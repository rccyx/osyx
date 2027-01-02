#include "center/stack.hpp"

#include "card/age.hpp"
#include "card/card.hpp"

#include <QDateTime>
#include <QList>
#include <QtTypes>
#include <algorithm>
#include <ranges>

namespace notifications {

bool share_stack(const Card& newer, const Card& oldest, const QDateTime& now)
{
  constexpr qint64 TOGETHER = 120;
  const auto when = day(oldest.time, now);
  if (when != day(newer.time, now)) {
    return false;
  }
  const bool today = when == day(now.toSecsSinceEpoch(), now);
  return !today || newer.time - oldest.time <= TOGETHER;
}

bool Stack::folded() const
{
  return !open && cards.size() > 1;
}

QList<Stack> stack_up(const QList<Card>& newest_first, const QDateTime& now)
{
  QList<Stack> stacks;
  for (const auto& card : newest_first | std::views::reverse) {
    if (stacks.isEmpty() || !share_stack(card, stacks.last().cards.last(), now)) {
      stacks.append(Stack{});
    }
    stacks.last().cards.prepend(card);
  }
  std::ranges::reverse(stacks);
  return stacks;
}

}
