#include "card/age.hpp"

#include <QDateTime>
#include <QString>
#include <QTimeZone>
#include <QtTypes>

namespace notifications {

QString age(qint64 time, const QDateTime& now)
{
  constexpr qint64 FRESH = 10;
  constexpr qint64 MINUTE = 60;
  constexpr qint64 HOUR = 60 * MINUTE;
  constexpr qint64 DAY = 24 * HOUR;
  const auto passed = now.toSecsSinceEpoch() - time;
  if (passed < FRESH) {
    return QStringLiteral("now");
  }
  if (passed < MINUTE) {
    return QStringLiteral("%1s ago").arg(passed);
  }
  if (passed < HOUR) {
    return QStringLiteral("%1m ago").arg(passed / MINUTE);
  }
  if (passed < DAY) {
    return QStringLiteral("%1h ago").arg(passed / HOUR);
  }
  return QStringLiteral("%1d ago").arg(passed / DAY);
}

QString day(qint64 time, const QDateTime& now)
{
  const auto date = QDateTime::fromSecsSinceEpoch(time, now.timeZone()).date();
  const auto days = date.daysTo(now.date());
  if (days <= 0) {
    return QStringLiteral("Today");
  }
  if (days == 1) {
    return QStringLiteral("Yesterday");
  }
  if (days == 2) {
    return QStringLiteral("2 days ago");
  }
  if (days <= 7) {
    return QStringLiteral("Last 7 days");
  }
  return days <= 30 ? QStringLiteral("Last 30 days") : QStringLiteral("Older");
}

}
