#ifndef VOICE_AUDIO_PLAYBACK_PLAYBACK_HPP
#define VOICE_AUDIO_PLAYBACK_PLAYBACK_HPP

#include "audio/file/reader.hpp"
#include "audio/parts.hpp"
#include "audio/playback/stream.hpp"
#include "audio/pulse/server.hpp"

#include <QObject>
#include <memory>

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
  Parts _parts;
  double _speed;
  Stream _stream;

public:
  Playback(pulse::Server& server, const Track& track);

  [[nodiscard]] double position() const;
  void stop();

Q_SIGNALS:
  void finished();
  void lost();
};

}

#endif
