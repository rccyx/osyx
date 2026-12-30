#include "library/recordings.hpp"

#include "audio/meter.hpp"
#include "library/recording.hpp"

#include <QByteArray>
#include <QDate>
#include <QDateTime>
#include <QHash>
#include <QList>
#include <QLocale>
#include <QModelIndex>
#include <QString>
#include <QVariant>
#include <QVariantMap>
#include <algorithm>
#include <iterator>
#include <optional>
#include <utility>

namespace voice {
namespace {

QString _spoken_date(const QDateTime& date)
{
  if (!date.isValid()) {
    return {};
  }
  const auto today = QDate::currentDate();
  constexpr int WEEK = 7;
  const auto english = QLocale(QLocale::English);
  const auto time = english.toString(date, "HH:mm");
  const auto days = date.date().daysTo(today);
  if (days == 0) {
    return "Today, " + time;
  }
  if (days == 1) {
    return "Yesterday, " + time;
  }
  if (days > 1 && days < WEEK) {
    return english.toString(date, "dddd, HH:mm");
  }
  const bool this_year = date.date().year() == today.year();
  return english.toString(date, this_year ? "MMMM d" : "MMMM d, yyyy");
}

}

Recordings::Recordings(QList<Recording> recordings)
    : _recordings(std::move(recordings))
{
}

int Recordings::rowCount(const QModelIndex& parent) const
{
  return parent.isValid() ? 0 : count();
}

QVariant Recordings::data(const QModelIndex& index, int role) const
{
  if (!has(index.row())) {
    return {};
  }
  const auto& recording = at(index.row());
  switch (static_cast<Role>(role)) {
    case Role::name:
      return recording.name;
    case Role::date:
      return _spoken_date(recording.changed);
    case Role::seconds:
      return recording.waveform.seconds;
    case Role::wave:
      return QVariant::fromValue(recording.waveform.bars);
  }
  return {};
}

QHash<int, QByteArray> Recordings::roleNames() const
{
  return {
      {std::to_underlying(Role::name),    "name"   },
      {std::to_underlying(Role::date),    "date"   },
      {std::to_underlying(Role::seconds), "seconds"},
      {std::to_underlying(Role::wave),    "wave"   }
  };
}

int Recordings::count() const
{
  return static_cast<int>(_recordings.size());
}

QString Recordings::summary() const
{
  return QString::number(count()) + (count() == 1 ? " Recording" : " Recordings");
}

std::optional<int> Recordings::row(const QString& name) const
{
  const auto found = std::ranges::find(_recordings, name, &Recording::name);
  if (found == _recordings.end()) {
    return std::nullopt;
  }
  return static_cast<int>(std::distance(_recordings.begin(), found));
}

bool Recordings::has(int row) const
{
  return row >= 0 && row < count();
}

const Recording& Recordings::at(int row) const
{
  return _recordings.at(row);
}

QVariantMap Recordings::details(const QString& name) const
{
  const auto found = row(name);
  const auto recording = found ? at(*found) : Recording{};
  return {
      {"name",    recording.name                              },
      {"date",    _spoken_date(recording.changed)             },
      {"seconds", recording.waveform.seconds                  },
      {"wave",    QVariant::fromValue(recording.waveform.bars)}
  };
}

void Recordings::add(const Recording& recording)
{
  const auto older =
      std::ranges::find_if(_recordings, [&recording](const Recording& other) {
        return other.changed <= recording.changed;
      });
  const auto row = static_cast<int>(std::distance(_recordings.begin(), older));
  beginInsertRows({}, row, row);
  _recordings.insert(row, recording);
  endInsertRows();
  Q_EMIT count_changed();
  Q_EMIT added(row);
}

void Recordings::remove(int row)
{
  beginRemoveRows({}, row, row);
  _recordings.removeAt(row);
  endRemoveRows();
  Q_EMIT count_changed();
}

void Recordings::rename(int row, const QString& name)
{
  _recordings[row].name = name;
  Q_EMIT dataChanged(index(row), index(row));
}

void Recordings::set_waveform(int row, const audio::Waveform& waveform)
{
  _recordings[row].waveform = waveform;
  Q_EMIT dataChanged(index(row), index(row));
}

}
