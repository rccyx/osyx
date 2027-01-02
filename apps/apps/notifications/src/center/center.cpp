#include "center/center.hpp"

#include "card/card.hpp"
#include "card/find.hpp"
#include "card/roles.hpp"
#include "center/stack.hpp"

#include <QByteArray>
#include <QDateTime>
#include <QHash>
#include <QList>
#include <QModelIndex>
#include <QTimer>
#include <QVariant>
#include <QtCore/qtmetamacros.h>
#include <QtTypes>
#include <algorithm>
#include <chrono>
#include <cstdint>
#include <iterator>
#include <optional>

namespace notifications {
namespace {

enum class StackRole : std::uint16_t
{
  under = static_cast<std::uint16_t>(Role::day) + 1,
  depth,
  opened
};

int _count_under(const Stack& stack)
{
  constexpr qsizetype MOST = 2;
  return stack.folded() ? static_cast<int>(std::min(stack.cards.size() - 1, MOST))
                        : 0;
}

}

Center::Center()
{
  _second.setInterval(std::chrono::seconds(1));
  connect(&_second, &QTimer::timeout, this, &Center::_age);
}

int Center::rowCount(const QModelIndex& parent) const
{
  return parent.isValid() ? 0 : static_cast<int>(_places.size());
}

QVariant Center::data(const QModelIndex& index, int role) const
{
  if (!checkIndex(index, CheckIndexOption::IndexIsValid)) {
    return {};
  }
  const auto place = _places.at(index.row());
  const auto& stack = _stacks.at(place.stack);
  switch (static_cast<StackRole>(role)) {
    case StackRole::under:
      return place.depth == 0 ? _count_under(stack) : 0;
    case StackRole::depth:
      return static_cast<int>(place.depth);
    case StackRole::opened:
      return stack.open && place.depth == 0;
  }
  return read_role(stack.cards.at(place.depth), static_cast<Role>(role));
}

QHash<int, QByteArray> Center::roleNames() const
{
  auto names = card_roles();
  names.insert(static_cast<int>(StackRole::under), "under");
  names.insert(static_cast<int>(StackRole::depth), "depth");
  names.insert(static_cast<int>(StackRole::opened), "opened");
  return names;
}

bool Center::is_open() const
{
  return _open;
}

bool Center::is_filled() const
{
  return _filled;
}

void Center::toggle()
{
  if (_open) {
    close();
    return;
  }
  _replace({});
  _set_filled(false);
  _open = true;
  _second.start();
  Q_EMIT openChanged();
  Q_EMIT wanted();
}

void Center::close()
{
  if (!_open) {
    return;
  }
  _open = false;
  _second.stop();
  Q_EMIT openChanged();
}

void Center::forget()
{
  if (!_open) {
    _set_filled(false);
    _replace({});
  }
}

void Center::fill(const QList<Card>& oldest_first)
{
  if (!_open) {
    return;
  }
  _replace({oldest_first.crbegin(), oldest_first.crend()});
  _set_filled(true);
}

void Center::add(const Card& card)
{
  if (const auto place = _find(card.id)) {
    _stacks[place->stack].cards[place->depth] = card;
    _refresh(place->stack);
    return;
  }
  if (!_stacks.isEmpty() && share_stack(card, _stacks.first().cards.last(),
                                        QDateTime::currentDateTime()))
  {
    _join(card);
    return;
  }
  beginInsertRows({}, 0, 0);
  _stacks.prepend(Stack{.cards = {card}});
  _lay_out();
  endInsertRows();
}

void Center::hide(quint32 id)
{
  const auto place = _find(id);
  if (place && !_stacks.at(place->stack).cards.at(place->depth).kept) {
    _drop(*place);
  }
}

void Center::click(int row)
{
  if (!_has(row)) {
    return;
  }
  if (_stack_at(row).folded()) {
    _unfold(row);
    return;
  }
  const auto place = _places.at(row);
  const auto id = _stack_at(row).cards.at(place.depth).id;
  _drop(place);
  Q_EMIT clicked(id);
}

void Center::remove(int row)
{
  if (!_has(row)) {
    return;
  }
  if (_stack_at(row).folded()) {
    _drop_stack(row);
    return;
  }
  const auto place = _places.at(row);
  const auto id = _stack_at(row).cards.at(place.depth).id;
  _drop(place);
  Q_EMIT removed(id);
}

void Center::fold(int row)
{
  if (!_has(row) || !_stack_at(row).open) {
    return;
  }
  const auto stack = _places.at(row).stack;
  const auto first = _first_row(stack);
  const auto last = first + static_cast<int>(_stacks.at(stack).cards.size()) - 1;
  beginRemoveRows({}, first + 1, last);
  _stacks[stack].open = false;
  _lay_out();
  endRemoveRows();
  _refresh(stack);
}

void Center::clear()
{
  if (!_places.isEmpty()) {
    beginRemoveRows({}, 0, rowCount() - 1);
    _stacks.clear();
    _lay_out();
    endRemoveRows();
  }
  Q_EMIT cleared();
}

bool Center::_has(int row) const
{
  return row >= 0 && row < rowCount();
}

const Stack& Center::_stack_at(int row) const
{
  return _stacks.at(_places.at(row).stack);
}

int Center::_first_row(qsizetype stack) const
{
  const auto found = std::ranges::find(_places, stack, &Place::stack);
  return static_cast<int>(std::distance(_places.begin(), found));
}

std::optional<Center::Place> Center::_find(quint32 id) const
{
  for (qsizetype stack = 0; stack < _stacks.size(); ++stack) {
    if (const auto depth = find_card(_stacks.at(stack).cards, id)) {
      return Place{.stack = stack, .depth = *depth};
    }
  }
  return std::nullopt;
}

void Center::_lay_out()
{
  _places.clear();
  for (qsizetype stack = 0; stack < _stacks.size(); ++stack) {
    const auto& pile = _stacks.at(stack);
    const auto seen = pile.folded() ? 1 : pile.cards.size();
    for (qsizetype depth = 0; depth < seen; ++depth) {
      _places.append(Place{.stack = stack, .depth = depth});
    }
  }
}

void Center::_refresh(qsizetype stack)
{
  const auto& pile = _stacks.at(stack);
  const auto first = _first_row(stack);
  const auto seen = pile.folded() ? 1 : static_cast<int>(pile.cards.size());
  Q_EMIT dataChanged(index(first), index(first + seen - 1));
}

void Center::_unfold(int row)
{
  const auto stack = _places.at(row).stack;
  const auto hidden = static_cast<int>(_stacks.at(stack).cards.size()) - 1;
  beginInsertRows({}, row + 1, row + hidden);
  _stacks[stack].open = true;
  _lay_out();
  endInsertRows();
  _refresh(stack);
}

void Center::_join(const Card& card)
{
  beginInsertRows({}, 0, 0);
  _stacks.first().cards.prepend(card);
  _lay_out();
  const bool folded = _stacks.first().folded();
  if (folded) {
    _places.insert(1, Place{.stack = 0, .depth = 1});
  }
  endInsertRows();
  if (folded) {
    beginRemoveRows({}, 1, 1);
    _places.removeAt(1);
    endRemoveRows();
  }
  _refresh(0);
}

void Center::_drop(Place place)
{
  auto& stack = _stacks[place.stack];
  if (stack.folded()) {
    stack.cards.removeAt(place.depth);
    _refresh(place.stack);
    return;
  }
  const auto row = _first_row(place.stack) + static_cast<int>(place.depth);
  const bool last = stack.cards.size() == 1;
  beginRemoveRows({}, row, row);
  if (last) {
    _stacks.removeAt(place.stack);
  }
  else {
    stack.cards.removeAt(place.depth);
    stack.open = stack.cards.size() > 1;
  }
  _lay_out();
  endRemoveRows();
  if (!last) {
    _refresh(place.stack);
  }
}

void Center::_drop_stack(int row)
{
  beginRemoveRows({}, row, row);
  const auto stack = _stacks.takeAt(_places.at(row).stack);
  _lay_out();
  endRemoveRows();
  for (const auto& card : stack.cards) {
    Q_EMIT removed(card.id);
  }
}

void Center::_replace(const QList<Card>& newest_first)
{
  beginResetModel();
  _stacks = stack_up(newest_first, QDateTime::currentDateTime());
  _lay_out();
  endResetModel();
}

void Center::_set_filled(bool filled)
{
  if (_filled != filled) {
    _filled = filled;
    Q_EMIT filledChanged();
  }
}

void Center::_age()
{
  if (!_places.isEmpty()) {
    Q_EMIT dataChanged(index(0), index(rowCount() - 1),
                       {static_cast<int>(Role::age), static_cast<int>(Role::day)});
  }
}

}
