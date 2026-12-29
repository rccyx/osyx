#ifndef VOICE_LIBRARY_TAKE_HPP
#define VOICE_LIBRARY_TAKE_HPP

#include "audio/file/writer.hpp"
#include "audio/format.hpp"
#include "audio/meter.hpp"

#include <QString>
#include <ryx/result.hpp>

namespace voice {

class Take final
{
private:
  QString _name;
  audio::Writer _file;
  audio::Meter _meter;

public:
  Take(QString name, audio::Writer file);

  [[nodiscard]] const QString& name() const;
  [[nodiscard]] audio::Waveform waveform() const;
  [[nodiscard]] ryx::Result<void, QString> add(const audio::Samples& samples);
  void close();
};

}

#endif
