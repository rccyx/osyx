#ifndef VOICE_PLAYER_PLAYER_HPP
#define VOICE_PLAYER_PLAYER_HPP

#include "audio/file/reader.hpp"
#include "audio/parts.hpp"
#include "audio/playback/playback.hpp"
#include "audio/pulse/server.hpp"
#include "library/library.hpp"

#include <QList>
#include <QObject>
#include <QString>
#include <memory>

namespace voice {

class Player final : public QObject
{
  Q_OBJECT
  Q_PROPERTY(bool playing READ playing NOTIFY changed)
  Q_PROPERTY(double speed READ speed WRITE set_speed NOTIFY changed)
  Q_PROPERTY(QList<double> speeds READ speeds CONSTANT)
private:
  audio::pulse::Server& _server;
  Library& _library;
  std::shared_ptr<audio::Reader> _file;
  std::unique_ptr<audio::Playback> _playback;
  audio::Parts _parts;
  double _position{};
  double _speed{1};

public:
  Player(audio::pulse::Server& server, Library& library);

  [[nodiscard]] bool playing() const;
  [[nodiscard]] double speed() const;
  [[nodiscard]] static QList<double> speeds();
  [[nodiscard]] double length() const;
  void set_speed(double speed);

  void load();
  void play(const audio::Parts& parts);
  void seek(double seconds);

  Q_INVOKABLE [[nodiscard]] double position() const;
  Q_INVOKABLE void begin();
  Q_INVOKABLE void toggle();
  Q_INVOKABLE void pause();
  Q_INVOKABLE void jump(double seconds);
  Q_INVOKABLE void next_speed();

Q_SIGNALS:
  void changed();
  void jumped();
  void said(const QString& message);

private:
  void _start();
  void _stop();
  void _finish();
  void _fail();
};

}

#endif
