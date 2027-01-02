#ifndef NOTIFICATIONS_CARD_ROLES_HPP
#define NOTIFICATIONS_CARD_ROLES_HPP

#include "card/card.hpp"

#include <QByteArray>
#include <QHash>
#include <QVariant>
#include <Qt>
#include <cstdint>

namespace notifications {

enum class Role : std::uint16_t
{
  id = Qt::UserRole + 1,
  title,
  body,
  icon,
  picture,
  letter,
  urgent,
  measured,
  progress,
  age,
  day
};

[[nodiscard]] QHash<int, QByteArray> card_roles();
[[nodiscard]] QVariant read_role(const Card& card, Role role);

}

#endif
