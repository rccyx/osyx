#ifndef VOICE_AUDIO_CAPTURE_CAPTURE_HPP
#define VOICE_AUDIO_CAPTURE_CAPTURE_HPP

#include "audio/capture/channels.hpp"
#include "audio/format.hpp"
#include "audio/pulse/mic.hpp"
#include "audio/pulse/server.hpp"

#include <QObject>
#include <cstddef>
#include <pulse/stream.h>

namespace voice::audio {

class Capture final : public QObject
{
  Q_OBJECT
private:
  pulse::Server& _server;
  Channels _channels;
  pa_stream* _stream{};

public:
  Capture(pulse::Server& server, const pulse::Mic& mic);
  ~Capture() override;
  Capture(const Capture&) = delete;
  Capture& operator=(const Capture&) = delete;
  Capture(Capture&&) = delete;
  Capture& operator=(Capture&&) = delete;

Q_SIGNALS:
  void heard(const voice::audio::Samples& samples);
  void lost();

private:
  void _connect(const pulse::Mic& mic);
  static void _on_state(pa_stream* stream, void* self);
  static void _on_read(pa_stream* stream, std::size_t bytes, void* self);
};

}

#endif
