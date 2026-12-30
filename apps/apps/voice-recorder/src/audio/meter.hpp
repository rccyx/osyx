#ifndef VOICE_AUDIO_METER_HPP
#define VOICE_AUDIO_METER_HPP

#include "audio/format.hpp"

#include <QList>
#include <cstdint>
#include <span>

namespace voice::audio {

struct Waveform
{
  double seconds{};
  QList<float> bars;
};

class Meter final
{
private:
  QList<float> _bars;
  double _energy{};
  int _rate;
  int _bar;
  int _filled{};
  std::int64_t _samples{};

public:
  explicit Meter(int rate = RATE);

  void add(std::span<const float> samples);
  [[nodiscard]] double seconds() const;
  [[nodiscard]] const QList<float>& bars() const;
  [[nodiscard]] Waveform waveform() const;
};

}

#endif
