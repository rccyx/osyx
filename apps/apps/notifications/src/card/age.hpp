#ifndef NOTIFICATIONS_CARD_AGE_HPP
#define NOTIFICATIONS_CARD_AGE_HPP

#include <QDateTime>
#include <QString>
#include <QtTypes>

namespace notifications {

[[nodiscard]] QString age(qint64 time, const QDateTime& now);
[[nodiscard]] QString day(qint64 time, const QDateTime& now);

}

#endif
