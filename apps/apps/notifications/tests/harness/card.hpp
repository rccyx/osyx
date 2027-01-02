#ifndef NOTIFICATIONS_TESTS_CARD_HPP
#define NOTIFICATIONS_TESTS_CARD_HPP

#include "card/card.hpp"

#include <QDateTime>
#include <QString>
#include <QtTypes>

[[nodiscard]] inline notifications::Card card(quint32 id, qint64 seconds_ago = 0)
{
  const auto title = QStringLiteral("card %1").arg(id);
  return {
      .id = id,
      .time = QDateTime::currentSecsSinceEpoch() - seconds_ago,
      .app = QStringLiteral("test"),
      .title = title,
      .body = QStringLiteral("body"),
      .face = {.icon = {}, .picture = {}, .letter = title.left(1).toUpper()},
      .urgent = false,
      .kept = true,
      .stays = false,
      .progress = {}
  };
}

#endif
