#ifndef VOICE_AUDIO_FORMAT_HPP
#define VOICE_AUDIO_FORMAT_HPP

#include <vector>

namespace voice::audio {

inline constexpr int RATE = 48000;
inline constexpr int BARS = 16;

using Samples = std::vector<float>;

}

#endif
