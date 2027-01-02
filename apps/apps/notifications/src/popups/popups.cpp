#include "popups/popups.hpp"

#include "card/card.hpp"
#include "card/find.hpp"
#include "card/roles.hpp"

#include <QAbstractItemModel>
#include <QByteArray>
#include <QHash>
#include <QModelIndex>
#include <QString>
#include <QTimer>
#include <QVariant>
#include <QtCore/qtmetamacros.h>
#include <QtTypes>
#include <algorithm>
#include <chrono>
#include <functional>

namespace notifications {

Popups::Popups()
{
  _second.setInterval(std::chrono::seconds(1));
  connect(&_second, &QTimer::timeout, this, &Popups::_age);
}

int Popups::rowCount(const QModelIndex& parent) const
{
  return parent.isValid() ? 0 : _shown;
}

QVariant Popups::data(const QModelIndex& index, int role) const
{
  if (!checkIndex(index, CheckIndexOption::IndexIsValid)) {
    return {};
  }
  const auto& card = _cards.at(index.row());
  const auto wanted = static_cast<Role>(role);
  return wanted == Role::age && !card.stays ? QString() : read_role(card, wanted);
}

QHash<int, QByteArray> Popups::roleNames() const
{
  return card_roles();
}

int Popups::shown() const
{
  return _shown;
}

int Popups::more() const
{
  return static_cast<int>(_cards.size()) - _shown;
}

void Popups::show(const Card& card)
{
  const auto row = find_card(_cards, card.id);
  if (!row) {
    _make_room();
    beginInsertRows({}, 0, 0);
    _cards.prepend(card);
    ++_shown;
    endInsertRows();
    _tell();
    return;
  }
  _cards[*row] = card;
  if (*row < _shown) {
    const auto place = index(*row);
    Q_EMIT dataChanged(place, place);
  }
  _tell();
}

void Popups::hide(quint32 id)
{
  const auto row = find_card(_cards, id);
  if (!row) {
    return;
  }
  if (_hovered == id) {
    _hovered.reset();
  }
  if (*row < _shown) {
    beginRemoveRows({}, *row, *row);
    _cards.removeAt(*row);
    --_shown;
    endRemoveRows();
    _show_next();
  }
  else {
    _cards.removeAt(*row);
  }
  _tell();
}

void Popups::clear()
{
  if (_cards.isEmpty()) {
    return;
  }
  if (_hovered) {
    hover(*_hovered, false);
  }
  beginRemoveRows({}, 0, _shown - 1);
  _cards.clear();
  _shown = 0;
  endRemoveRows();
  _tell();
}

void Popups::click(quint32 id)
{
  hide(id);
  Q_EMIT clicked(id);
}

void Popups::dismiss(quint32 id)
{
  hide(id);
  Q_EMIT dismissed(id);
}

void Popups::hover(quint32 id, bool inside)
{
  if (inside) {
    _hovered = id;
  }
  else if (_hovered == id) {
    _hovered.reset();
  }
  Q_EMIT hovered(id, inside);
}

void Popups::open_center()
{
  Q_EMIT centerWanted();
}

void Popups::_make_room()
{
  if (_shown < MOST) {
    return;
  }
  const auto oldest = _shown - 1;
  const auto id = _cards.at(oldest).id;
  if (_hovered == id) {
    hover(id, false);
  }
  beginRemoveRows({}, oldest, oldest);
  --_shown;
  endRemoveRows();
}

void Popups::_tell()
{
  const auto end = _cards.cbegin() + _shown;
  if (std::none_of(_cards.cbegin(), end, std::mem_fn(&Card::stays))) {
    _second.stop();
  }
  else if (!_second.isActive()) {
    _second.start();
  }
  Q_EMIT changed();
}

void Popups::_age()
{
  Q_EMIT dataChanged(index(0), index(_shown - 1), {static_cast<int>(Role::age)});
}

void Popups::_show_next()
{
  if (_shown == MOST || _shown == _cards.size()) {
    return;
  }
  beginInsertRows({}, _shown, _shown);
  ++_shown;
  endInsertRows();
}

}
