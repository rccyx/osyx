#ifndef VOICE_AUDIO_PLAYBACK_PLAYBACK_HPP
#define VOICE_AUDIO_PLAYBACK_PLAYBACK_HPP

#include "audio/file.hpp"
#include "audio/parts.hpp"
#include "audio/playback/stretch.hpp"
#include "audio/pulse.hpp"

#include <QObject>
#include <QString>
#include <cstddef>
#include <memory>
#include <pulse/operation.h>
#include <pulse/stream.h>

namespace voice::audio {

struct Track
{
  std::shared_ptr<Reader> file;
  Parts parts;
  double speed{1};
};

class Playback final : public QObject
{
  Q_OBJECT
private:
  pulse::Connection _pulse;
  Track _track;
  Stretch _sound;
  pa_stream* _stream{};
  pa_operation* _drain{};
  bool _ended{false};

public:
  Playback(const pulse::Connection& pulse, const Track& track);
  ~Playback() override;
  Playback(const Playback&) = delete;
  Playback& operator=(const Playback&) = delete;
  Playback(Playback&&) = delete;
  Playback& operator=(Playback&&) = delete;

  [[nodiscard]] double position() const;
  void stop();

Q_SIGNALS:
  void finished();
  void lost(const QString& cause);

private:
  void _connect();
  void _feed();
  void _lose(const QString& cause);
  [[nodiscard]] double _heard() const;
  static void _on_state(pa_stream* stream, void* self);
  static void _on_write(pa_stream* stream, std::size_t bytes, void* self);
  static void _on_drained(pa_stream* stream, int success, void* self);
};

}

#endif
