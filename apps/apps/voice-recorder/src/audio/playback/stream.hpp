#ifndef VOICE_AUDIO_PLAYBACK_STREAM_HPP
#define VOICE_AUDIO_PLAYBACK_STREAM_HPP

#include "audio/playback/stretch.hpp"
#include "audio/pulse/server.hpp"

#include <QObject>
#include <cstddef>
#include <pulse/operation.h>
#include <pulse/stream.h>

namespace voice::audio {

struct Sound
{
  Source source;
  int rate;
};

class Stream final : public QObject
{
  Q_OBJECT
private:
  pulse::Server& _server;
  Source _source;
  pa_stream* _stream{};
  pa_operation* _drain{};
  bool _ended{false};

public:
  Stream(pulse::Server& server, Sound sound);
  ~Stream() override;
  Stream(const Stream&) = delete;
  Stream& operator=(const Stream&) = delete;
  Stream(Stream&&) = delete;
  Stream& operator=(Stream&&) = delete;

  [[nodiscard]] double seconds() const;
  void stop();

Q_SIGNALS:
  void finished();
  void lost();

private:
  void _connect(int rate);
  void _feed();
  static void _on_state(pa_stream* stream, void* self);
  static void _on_write(pa_stream* stream, std::size_t bytes, void* self);
  static void _on_drained(pa_stream* stream, int success, void* self);
};

}

#endif
