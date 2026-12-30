#include "audio/playback/playback.hpp"

#include "audio/file.hpp"
#include "audio/format.hpp"
#include "audio/parts.hpp"
#include "audio/playback/stretch.hpp"
#include "audio/pulse.hpp"

#include <QString>
#include <QTimer>
#include <algorithm>
#include <cstddef>
#include <cstdint>
#include <functional>
#include <limits>
#include <memory>
#include <pulse/def.h>
#include <pulse/operation.h>
#include <pulse/sample.h>
#include <pulse/stream.h>
#include <pulse/timeval.h>
#include <ryx/result.hpp>
#include <span>
#include <utility>

namespace voice::audio {
namespace {

using Lost = std::function<void(const QString&)>;

class Excerpt final
{
private:
  std::shared_ptr<Reader> _file;
  Parts _parts;
  Lost _lost;
  std::size_t _next{};
  std::size_t _left{};

public:
  Excerpt(const Track& track, Lost lost)
      : _file(track.file)
      , _parts(track.parts)
      , _lost(std::move(lost))
  {
  }

  [[nodiscard]] std::size_t operator()(std::span<float> samples)
  {
    ryx::Result<void, QString> ready = ryx::ok();
    while (ready && _left == 0 && _next < _parts.size()) {
      const auto& part = _parts.at(_next++);
      _left = _file->samples_in(part.seconds());
      ready = _file->seek(part.start);
    }
    const auto count = ready.and_then([&] {
      return _file->read(samples.first(std::min(samples.size(), _left)));
    });
    if (!count) {
      _lost(count.error());
      return 0;
    }
    _left -= *count;
    return *count;
  }
};

}

Playback::Playback(const pulse::Connection& pulse, const Track& track)
    : _pulse(pulse)
    , _track(track)
    , _sound(Excerpt(track, [this](const QString& cause) { _lose(cause); }),
             {.speed = track.speed, .rate = track.file->rate()})
{
  _connect();
}

Playback::~Playback()
{
  if (_stream == nullptr) {
    return;
  }
  const pulse::Locked locked(_pulse);
  pa_stream_set_state_callback(_stream, nullptr, nullptr);
  pa_stream_set_write_callback(_stream, nullptr, nullptr);
  if (_drain != nullptr) {
    pa_operation_cancel(_drain);
    pa_operation_unref(_drain);
  }
  pulse::release(pa_stream_flush(_stream, nullptr, nullptr));
  pa_stream_disconnect(_stream);
  pa_stream_unref(_stream);
}

double Playback::position() const
{
  return second_after(_track.parts, _heard() * _track.speed);
}

void Playback::stop()
{
  _ended = true;
}

double Playback::_heard() const
{
  if (_stream == nullptr) {
    return 0;
  }
  const pulse::Locked locked(_pulse);
  pa_usec_t time = 0;
  if (pa_stream_get_time(_stream, &time) < 0) {
    return 0;
  }
  return static_cast<double>(time) / PA_USEC_PER_SEC;
}

void Playback::_connect()
{
  const pa_sample_spec spec{.format = PA_SAMPLE_FLOAT32NE,
                            .rate =
                                static_cast<std::uint32_t>(_track.file->rate()),
                            .channels = 1};
  const pa_buffer_attr buffer{
      .maxlength = UINT32_MAX,
      .tlength = static_cast<std::uint32_t>(pa_bytes_per_second(&spec) / 5),
      .prebuf = UINT32_MAX,
      .minreq = UINT32_MAX,
      .fragsize = UINT32_MAX};
  // NOLINTNEXTLINE(clang-analyzer-optin.core.EnumCastOutOfRange)
  constexpr auto FLAGS = static_cast<pa_stream_flags_t>(
      PA_STREAM_ADJUST_LATENCY | PA_STREAM_AUTO_TIMING_UPDATE |
      PA_STREAM_INTERPOLATE_TIMING);
  const pulse::Locked locked(_pulse);
  if (_pulse.context != nullptr) {
    _stream = pa_stream_new(_pulse.context, "Playback", &spec, nullptr);
  }
  if (_stream == nullptr) {
    _lose(pulse::problem(_pulse));
    return;
  }
  pa_stream_set_state_callback(_stream, _on_state, this);
  pa_stream_set_write_callback(_stream, _on_write, this);
  if (pa_stream_connect_playback(_stream, nullptr, &buffer, FLAGS, nullptr,
                                 nullptr) < 0)
  {
    _lose(pulse::problem(_pulse));
  }
}

void Playback::_feed()
{
  const pulse::Locked locked(_pulse);
  if (_ended || pa_stream_get_state(_stream) != PA_STREAM_READY) {
    return;
  }
  const auto room = pa_stream_writable_size(_stream);
  if (room == std::numeric_limits<std::size_t>::max() || room < sizeof(float)) {
    return;
  }
  Samples samples(room / sizeof(float));
  samples.resize(_sound.read(samples));
  if (samples.empty()) {
    _ended = true;
    _drain = pa_stream_drain(_stream, _on_drained, this);
    return;
  }
  pa_stream_write(_stream, samples.data(), samples.size() * sizeof(float), nullptr,
                  0, PA_SEEK_RELATIVE);
}

void Playback::_lose(const QString& cause)
{
  QTimer::singleShot(0, this, [this, cause] { Q_EMIT lost(cause); });
}

void Playback::_on_state(pa_stream* stream, void* self)
{
  if (!PA_STREAM_IS_GOOD(pa_stream_get_state(stream))) {
    auto* playback = static_cast<Playback*>(self);
    playback->_lose(pulse::problem(playback->_pulse));
  }
}

void Playback::_on_write([[maybe_unused]] pa_stream* stream,
                         [[maybe_unused]] std::size_t bytes, void* self)
{
  auto* playback = static_cast<Playback*>(self);
  QTimer::singleShot(0, playback, [playback] { playback->_feed(); });
}

void Playback::_on_drained([[maybe_unused]] pa_stream* stream,
                           [[maybe_unused]] int success, void* self)
{
  auto* playback = static_cast<Playback*>(self);
  QTimer::singleShot(0, playback, &Playback::finished);
}

}
