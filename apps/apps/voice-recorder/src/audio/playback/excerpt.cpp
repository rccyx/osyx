#include "audio/playback/excerpt.hpp"

#include "audio/file/reader.hpp"
#include "audio/format.hpp"
#include "audio/parts.hpp"

#include <algorithm>
#include <cstddef>
#include <memory>
#include <span>
#include <utility>

namespace voice::audio {

Excerpt::Excerpt(std::shared_ptr<Reader> file, Parts parts)
    : _file(std::move(file))
    , _parts(std::move(parts))
{
}

std::size_t Excerpt::read(std::span<float> samples)
{
  while (_left == 0 && _next < _parts.size()) {
    _open_next_part();
  }
  const auto wanted = std::min(samples.size(), _left);
  const auto count = _file->read(samples.first(wanted));
  _left -= count;
  return count;
}

void Excerpt::_open_next_part()
{
  const auto& part = _parts.at(_next++);
  _file->seek(part.start);
  _left = samples_in({.seconds = part.seconds(), .rate = _file->rate()});
}

}
