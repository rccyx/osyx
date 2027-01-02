#include "app/desk.hpp"

#include "center/center.hpp"
#include "herald/herald.hpp"
#include "popups/popups.hpp"

#include <QObject>

namespace notifications {

Desk::Desk(Herald& herald)
    : _herald(&herald)
{
  _hear();
  _answer();
}

Popups& Desk::popups()
{
  return _popups;
}

Center& Desk::center()
{
  return _center;
}

void Desk::_hear()
{
  connect(_herald, &Herald::arrived, this, &Desk::_place);
  connect(_herald, &Herald::hidden, &_popups, &Popups::hide);
  connect(_herald, &Herald::hidden, &_center, &Center::hide);
  connect(_herald, &Herald::toggled, &_center, &Center::toggle);
  connect(_herald, &Herald::remembered, &_center, &Center::fill);
}

void Desk::_answer()
{
  connect(&_popups, &Popups::clicked, _herald, &Herald::click);
  connect(&_popups, &Popups::dismissed, _herald, &Herald::remove);
  connect(&_popups, &Popups::hovered, _herald, &Herald::hover);
  connect(&_popups, &Popups::centerWanted, &_center, &Center::toggle);
  connect(&_center, &Center::wanted, &_popups, &Popups::clear);
  connect(&_center, &Center::wanted, _herald, &Herald::ask_history);
  connect(&_center, &Center::clicked, _herald, &Herald::click);
  connect(&_center, &Center::removed, _herald, &Herald::remove);
  connect(&_center, &Center::cleared, _herald, &Herald::clear);
}

void Desk::_place(const Card& card, bool popup)
{
  if (_center.is_open()) {
    _center.add(card);
  }
  else if (popup) {
    _popups.show(card);
  }
  else {
    _popups.hide(card.id);
  }
}

}
