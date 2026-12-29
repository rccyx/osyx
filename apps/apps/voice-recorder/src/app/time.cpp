#include "app/time.hpp"

#include <QString>
#include <QtTypes>
#include <cmath>

namespace voice {
namespace {

constexpr qint64 MINUTE = 60;
constexpr qint64 HOUR = 60 * MINUTE;

constexpr double NUDGE = 0.001;

QString _two(qint64 number)
{
  return QStringLiteral("%1").arg(number, 2, 10, QChar(u'0'));
}

QString _minutes(qint64 seconds)
{
  return QString::number(seconds / MINUTE) + ":" + _two(seconds % MINUTE);
}

}

QString Time::digits(double seconds)
{
  constexpr qint64 PARTS = 100;
  const auto parts = static_cast<qint64>((seconds * PARTS) + NUDGE);
  const auto whole = parts / PARTS;
  const auto clock = _two(whole % HOUR / MINUTE) + ":" + _two(whole % MINUTE) +
                     "." + _two(parts % PARTS);
  return whole < HOUR ? clock : QString::number(whole / HOUR) + ":" + clock;
}

QString Time::tenths(double seconds)
{
  constexpr qint64 PARTS = 10;
  const auto parts = static_cast<qint64>((seconds * PARTS) + NUDGE);
  return _minutes(parts / PARTS) + "." + QString::number(parts % PARTS);
}

QString Time::length(double seconds)
{
  const auto whole = std::llround(seconds);
  if (whole < HOUR) {
    return _minutes(whole);
  }
  return QString::number(whole / HOUR) + ":" + _two(whole % HOUR / MINUTE) + ":" +
         _two(whole % MINUTE);
}

}
