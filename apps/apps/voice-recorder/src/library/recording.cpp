#include "library/recording.hpp"

#include <QDateTime>
#include <QLocale>
#include <QString>

namespace voice {

QString spoken_date(const QDateTime& date, const QDateTime& now)
{
  if (!date.isValid()) {
    return {};
  }
  constexpr int WEEK = 7;
  const auto english = QLocale(QLocale::English);
  const auto time = english.toString(date, "HH:mm");
  const auto days = date.date().daysTo(now.date());
  if (days == 0) {
    return "Today, " + time;
  }
  if (days == 1) {
    return "Yesterday, " + time;
  }
  if (days > 1 && days < WEEK) {
    return english.toString(date, "dddd, HH:mm");
  }
  const bool this_year = date.date().year() == now.date().year();
  return english.toString(date, this_year ? "MMMM d" : "MMMM d, yyyy");
}

}
