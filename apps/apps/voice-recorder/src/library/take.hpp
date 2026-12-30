#ifndef VOICE_LIBRARY_TAKE_HPP
#define VOICE_LIBRARY_TAKE_HPP

#include "audio/file.hpp"
#include "audio/meter.hpp"

#include <QList>
#include <QString>
#include <ryx/ryx.hpp>
#include <span>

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
  [[nodiscard]] double seconds() const;
  [[nodiscard]] const QList<float>& bars() const;
  [[nodiscard]] audio::Waveform waveform() const;

  [[nodiscard]] auto add(std::span<const float> samples)
  {
    return ryx::run<"TakeUnwritten">([this, samples] {
             return _file.write(samples).transform(
                 [this, samples] { _meter.add(samples); });
           })
        .msg<"Can't save more">();
  }

  [[nodiscard]] auto close()
  {
    return ryx::run<"TakeUnfinished">([this] { return _file.close(); })
        .msg<"can't finish the recording">()
        .ctx(_name);
  }
};

}

#endif
