#ifndef VOICE_AUDIO_CAPTURE_CAPTURE_HPP
#define VOICE_AUDIO_CAPTURE_CAPTURE_HPP

#include "audio/capture/channels.hpp"
#include "audio/capture/mic.hpp"
#include "audio/format.hpp"
#include "audio/pulse.hpp"

#include <QObject>
#include <QString>
#include <cstddef>
#include <pulse/stream.h>

namespace voice::audio {

class Capture final : public QObject
{
  Q_OBJECT
private:
  pulse::Connection _pulse;
  Channels _channels;
  pa_stream* _stream{};

public:
  Capture(const pulse::Connection& pulse, const Mic& mic);
  ~Capture() override;
  Capture(const Capture&) = delete;
  Capture& operator=(const Capture&) = delete;
  Capture(Capture&&) = delete;
  Capture& operator=(Capture&&) = delete;

Q_SIGNALS:
  void heard(const voice::audio::Samples& samples);
  void lost(const QString& cause);

private:
  void _connect(const Mic& mic);
  void _lose(const QString& cause);
  static void _on_state(pa_stream* stream, void* self);
  static void _on_read(pa_stream* stream, std::size_t bytes, void* self);
};

}

#endif
