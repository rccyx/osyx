#ifndef NOTIFICATIONS_HERALD_MESSAGE_HPP
#define NOTIFICATIONS_HERALD_MESSAGE_HPP

#include "card/card.hpp"
#include "icons/icons.hpp"

#include <QByteArray>
#include <QList>
#include <QString>
#include <QtTypes>
#include <ryx/result.hpp>
#include <variant>

namespace notifications {

struct Arrived
{
  Card card;
  bool popup{false};
};

struct Hidden
{
  quint32 id{0};
};

struct Toggled
{
};

struct History
{
  QList<Card> cards;
};

using Message = std::variant<Arrived, Hidden, Toggled, History>;

[[nodiscard]] ryx::Result<Message, QString>
read_message(const QByteArray& line, const osyx::icons::Icons& icons);

}

#endif
