#include "card/roles.hpp"

#include "card/age.hpp"
#include "card/card.hpp"

#include <QByteArray>
#include <QDateTime>
#include <QHash>
#include <QVariant>

namespace notifications {

QHash<int, QByteArray> card_roles()
{
  return {
      {static_cast<int>(Role::id),       "cardId"  },
      {static_cast<int>(Role::title),    "title"   },
      {static_cast<int>(Role::body),     "body"    },
      {static_cast<int>(Role::icon),     "icon"    },
      {static_cast<int>(Role::picture),  "picture" },
      {static_cast<int>(Role::letter),   "letter"  },
      {static_cast<int>(Role::urgent),   "urgent"  },
      {static_cast<int>(Role::measured), "measured"},
      {static_cast<int>(Role::progress), "progress"},
      {static_cast<int>(Role::age),      "age"     },
      {static_cast<int>(Role::day),      "day"     }
  };
}

QVariant read_role(const Card& card, Role role)
{
  switch (role) {
    case Role::id:
      return card.id;
    case Role::title:
      return card.title;
    case Role::body:
      return card.body;
    case Role::icon:
      return card.face.icon;
    case Role::picture:
      return card.face.picture;
    case Role::letter:
      return card.face.letter;
    case Role::urgent:
      return card.urgent;
    case Role::measured:
      return card.progress.has_value();
    case Role::progress:
      return card.progress.value_or(0);
    case Role::age:
      return age(card.time, QDateTime::currentDateTime());
    case Role::day:
      return day(card.time, QDateTime::currentDateTime());
  }
  return {};
}

}
