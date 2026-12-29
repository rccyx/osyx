#ifndef VOICE_AUDIO_PLAYBACK_EXCERPT_HPP
#define VOICE_AUDIO_PLAYBACK_EXCERPT_HPP

#include "audio/file/reader.hpp"
#include "audio/parts.hpp"

#include <cstddef>
#include <memory>
#include <span>

namespace voice::audio {

class Excerpt final
{
private:
  std::shared_ptr<Reader> _file;
  Parts _parts;
  std::size_t _next{};
  std::size_t _left{};

public:
  Excerpt(std::shared_ptr<Reader> file, Parts parts);

  [[nodiscard]] std::size_t read(std::span<float> samples);

private:
  void _open_next_part();
};

}

#endif
