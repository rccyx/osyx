#ifndef NOTIFICATIONS_CARD_CARD_HPP
#define NOTIFICATIONS_CARD_CARD_HPP

#include "card/face.hpp"

#include <QString>
#include <QtTypes>
#include <optional>

namespace notifications {

struct Card
{
  quint32 id{0};
  qint64 time{0};
  QString app;
  QString title;
  QString body;
  Face face;
  bool urgent{false};
  bool kept{true};
  bool stays{false};
  std::optional<int> progress;
};

}

#endif
