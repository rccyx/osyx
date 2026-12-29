#ifndef VOICE_LIBRARY_RECORDING_HPP
#define VOICE_LIBRARY_RECORDING_HPP

#include "audio/meter.hpp"

#include <QDateTime>
#include <QString>
#include <QtTypes>

namespace voice {

struct Recording
{
  QString name;
  QDateTime changed;
  qint64 size{};
  audio::Waveform waveform;
};

[[nodiscard]] QString spoken_date(const QDateTime& date, const QDateTime& now);

}

#endif
