#ifndef VOICE_AUDIO_PLAYBACK_STRETCH_HPP
#define VOICE_AUDIO_PLAYBACK_STRETCH_HPP

#include "audio/format.hpp"

#include <cstddef>
#include <functional>
#include <span>

namespace voice::audio {

using Source = std::move_only_function<std::size_t(std::span<float>)>;

class Stretch final
{
private:
  Source _source;
  double _speed;
  std::size_t _hop;
  std::size_t _reach;
  Samples _input;
  Samples _tail;
  Samples _ready;
  std::size_t _taken{};
  std::size_t _heard{};
  double _position{};
  bool _ended{false};

public:
  struct Pace
  {
    double speed{1};
    int rate{RATE};
  };

  Stretch(Source source, const Pace& pace);

  [[nodiscard]] std::size_t read(std::span<float> samples);

private:
  [[nodiscard]] bool _fill();
  void _step();
  [[nodiscard]] std::size_t _match(std::size_t around) const;
  [[nodiscard]] float _likeness(std::size_t start) const;
  void _drop(std::size_t count);
};

}

#endif
