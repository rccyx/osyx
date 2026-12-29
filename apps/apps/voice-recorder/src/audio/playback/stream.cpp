#include "audio/playback/stream.hpp"

#include "audio/format.hpp"
#include "audio/pulse/locked.hpp"
#include "audio/pulse/release.hpp"
#include "audio/pulse/server.hpp"

#include <QTimer>
#include <cstddef>
#include <cstdint>
#include <limits>
#include <pulse/def.h>
#include <pulse/operation.h>
#include <pulse/sample.h>
#include <pulse/stream.h>
#include <pulse/timeval.h>
#include <utility>

namespace voice::audio {

Stream::Stream(pulse::Server& server, Sound sound)
    : _server(server)
    , _source(std::move(sound.source))
{
  _connect(sound.rate);
}

Stream::~Stream()
{
  if (_stream == nullptr) {
    return;
  }
  const pulse::Locked locked(_server.loop());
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

double Stream::seconds() const
{
  if (_stream == nullptr) {
    return 0;
  }
  const pulse::Locked locked(_server.loop());
  pa_usec_t time = 0;
  if (pa_stream_get_time(_stream, &time) < 0) {
    return 0;
  }
  return static_cast<double>(time) / PA_USEC_PER_SEC;
}

void Stream::stop()
{
  _ended = true;
}

void Stream::_connect(int rate)
{
  const pa_sample_spec spec{.format = PA_SAMPLE_FLOAT32NE,
                            .rate = static_cast<std::uint32_t>(rate),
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
  const pulse::Locked locked(_server.loop());
  if (_server.context() != nullptr) {
    _stream = pa_stream_new(_server.context(), "Playback", &spec, nullptr);
  }
  if (_stream == nullptr) {
    QTimer::singleShot(0, this, &Stream::lost);
    return;
  }
  pa_stream_set_state_callback(_stream, _on_state, this);
  pa_stream_set_write_callback(_stream, _on_write, this);
  if (pa_stream_connect_playback(_stream, nullptr, &buffer, FLAGS, nullptr,
                                 nullptr) < 0)
  {
    QTimer::singleShot(0, this, &Stream::lost);
  }
}

void Stream::_feed()
{
  const pulse::Locked locked(_server.loop());
  if (_ended || pa_stream_get_state(_stream) != PA_STREAM_READY) {
    return;
  }
  const auto room = pa_stream_writable_size(_stream);
  if (room == std::numeric_limits<std::size_t>::max() || room < sizeof(float)) {
    return;
  }
  Samples samples(room / sizeof(float));
  samples.resize(_source(samples));
  if (samples.empty()) {
    _ended = true;
    _drain = pa_stream_drain(_stream, _on_drained, this);
    return;
  }
  pa_stream_write(_stream, samples.data(), samples.size() * sizeof(float), nullptr,
                  0, PA_SEEK_RELATIVE);
}

void Stream::_on_state(pa_stream* stream, void* self)
{
  if (!PA_STREAM_IS_GOOD(pa_stream_get_state(stream))) {
    auto* owner = static_cast<Stream*>(self);
    QTimer::singleShot(0, owner, &Stream::lost);
  }
}

void Stream::_on_write([[maybe_unused]] pa_stream* stream,
                       [[maybe_unused]] std::size_t bytes, void* self)
{
  auto* owner = static_cast<Stream*>(self);
  QTimer::singleShot(0, owner, [owner] { owner->_feed(); });
}

void Stream::_on_drained([[maybe_unused]] pa_stream* stream,
                         [[maybe_unused]] int success, void* self)
{
  auto* owner = static_cast<Stream*>(self);
  QTimer::singleShot(0, owner, &Stream::finished);
}

}
