#ifndef VOICE_AUDIO_CAPTURE_CHANNELS_HPP
#define VOICE_AUDIO_CAPTURE_CHANNELS_HPP

#include "audio/format.hpp"

#include <cstddef>
#include <optional>
#include <span>
#include <vector>

namespace voice::audio {

struct Layout
{
  std::size_t channels{1};
  std::optional<std::size_t> mic;
};

class Channels final
{
private:
  Layout _layout;
  std::vector<double> _energy;
  std::vector<double> _shared;
  std::vector<float> _gains;
  std::optional<std::size_t> _picked;

public:
  explicit Channels(const Layout& layout);

  [[nodiscard]] Samples mono(std::span<const float> interleaved);

private:
  void _measure(std::span<const float> interleaved);
  void _pick();
  [[nodiscard]] double _score(std::size_t channel) const;
  [[nodiscard]] std::vector<float> _targets() const;
};

}

#endif
