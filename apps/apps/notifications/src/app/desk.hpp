#ifndef NOTIFICATIONS_APP_DESK_HPP
#define NOTIFICATIONS_APP_DESK_HPP

#include "center/center.hpp"
#include "herald/herald.hpp"
#include "popups/popups.hpp"

#include <QObject>

namespace notifications {

class Desk final : public QObject
{
  Q_OBJECT
private:
  Herald* _herald;
  Popups _popups;
  Center _center;

public:
  explicit Desk(Herald& herald);

  [[nodiscard]] Popups& popups();
  [[nodiscard]] Center& center();

private:
  void _hear();
  void _answer();
  void _place(const Card& card, bool popup);
};

}

#endif
