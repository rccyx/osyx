#include "audio/capture/capture.hpp"

#include "audio/capture/mic.hpp"
#include "audio/format.hpp"
#include "audio/pulse.hpp"

#include <QString>
#include <QTimer>
#include <cstddef>
#include <cstdint>
#include <pulse/def.h>
#include <pulse/sample.h>
#include <pulse/stream.h>
#include <span>
#include <utility>

namespace voice::audio {

Capture::Capture(const pulse::Connection& pulse, const Mic& mic)
    : _pulse(pulse)
    , _channels(mic.layout)
{
  _connect(mic);
}

Capture::~Capture()
{
  if (_stream == nullptr) {
    return;
  }
  const pulse::Locked locked(_pulse);
  pa_stream_set_state_callback(_stream, nullptr, nullptr);
  pa_stream_set_read_callback(_stream, nullptr, nullptr);
  pa_stream_disconnect(_stream);
  pa_stream_unref(_stream);
}

void Capture::_connect(const Mic& mic)
{
  const pa_sample_spec spec{.format = PA_SAMPLE_FLOAT32NE,
                            .rate = RATE,
                            .channels = mic.map.channels};
  const auto frame = pa_frame_size(&spec);
  const pa_buffer_attr buffer{.maxlength = UINT32_MAX,
                              .tlength = UINT32_MAX,
                              .prebuf = UINT32_MAX,
                              .minreq = UINT32_MAX,
                              .fragsize =
                                  static_cast<std::uint32_t>(frame * RATE / 100)};
  const pulse::Locked locked(_pulse);
  if (_pulse.context != nullptr) {
    _stream = pa_stream_new(_pulse.context, "Recording", &spec, &mic.map);
  }
  if (_stream == nullptr) {
    _lose(pulse::problem(_pulse));
    return;
  }
  pa_stream_set_state_callback(_stream, _on_state, this);
  pa_stream_set_read_callback(_stream, _on_read, this);
  // NOLINTNEXTLINE(clang-analyzer-optin.core.EnumCastOutOfRange)
  constexpr auto FLAGS = static_cast<pa_stream_flags_t>(PA_STREAM_ADJUST_LATENCY |
                                                        PA_STREAM_DONT_MOVE);
  if (pa_stream_connect_record(_stream, mic.source.constData(), &buffer, FLAGS) <
      0)
  {
    _lose(pulse::problem(_pulse));
  }
}

void Capture::_lose(const QString& cause)
{
  QTimer::singleShot(0, this, [this, cause] { Q_EMIT lost(cause); });
}

void Capture::_on_state(pa_stream* stream, void* self)
{
  if (!PA_STREAM_IS_GOOD(pa_stream_get_state(stream))) {
    auto* capture = static_cast<Capture*>(self);
    capture->_lose(pulse::problem(capture->_pulse));
  }
}

void Capture::_on_read(pa_stream* stream, [[maybe_unused]] std::size_t bytes,
                       void* self)
{
  auto* capture = static_cast<Capture*>(self);
  while (pa_stream_readable_size(stream) > 0) {
    const void* heard = nullptr;
    std::size_t size = 0;
    if (pa_stream_peek(stream, &heard, &size) < 0 || size == 0) {
      return;
    }
    Samples frames(size / sizeof(float));
    if (heard != nullptr) {
      const std::span given(static_cast<const float*>(heard), frames.size());
      frames.assign(given.begin(), given.end());
    }
    pa_stream_drop(stream);
    QTimer::singleShot(0, capture, [capture, frames = std::move(frames)] {
      Q_EMIT capture->heard(capture->_channels.mono(frames));
    });
  }
}

}
