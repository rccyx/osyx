#ifndef VOICE_AUDIO_FORMAT_HPP
#define VOICE_AUDIO_FORMAT_HPP

#include <cmath>
#include <cstddef>
#include <vector>

namespace voice::audio {

inline constexpr int RATE = 48000;
inline constexpr int BARS = 16;

using Samples = std::vector<float>;

struct Duration
{
  double seconds;
  int rate;
};

[[nodiscard]] inline std::size_t samples_in(const Duration& duration)
{
  return static_cast<std::size_t>(std::llround(duration.seconds * duration.rate));
}

}

#endif
