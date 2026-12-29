#include "audio/playback/playback.hpp"

#include "audio/parts.hpp"
#include "audio/playback/excerpt.hpp"
#include "audio/playback/stream.hpp"
#include "audio/playback/stretch.hpp"
#include "audio/pulse/server.hpp"

#include <QObject>
#include <utility>

namespace voice::audio {
namespace {

Sound _sound(const Track& track)
{
  const auto rate = track.file->rate();
  auto excerpt = [excerpt =
                      Excerpt(track.file, track.parts)](auto samples) mutable {
    return excerpt.read(samples);
  };
  auto stretch = Stretch(std::move(excerpt), {.speed = track.speed, .rate = rate});
  return {.source = [stretch = std::move(stretch)](
                        auto samples) mutable { return stretch.read(samples); },
          .rate = rate};
}

}

Playback::Playback(pulse::Server& server, const Track& track)
    : _parts(track.parts)
    , _speed(track.speed)
    , _stream(server, _sound(track))
{
  connect(&_stream, &Stream::finished, this, &Playback::finished);
  connect(&_stream, &Stream::lost, this, &Playback::lost);
}

double Playback::position() const
{
  return second_after(_parts, _stream.seconds() * _speed);
}

void Playback::stop()
{
  _stream.stop();
}

}
