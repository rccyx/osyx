#ifndef VOICE_PLAYER_PLAYER_HPP
#define VOICE_PLAYER_PLAYER_HPP

#include "audio/audio.hpp"
#include "audio/file.hpp"
#include "audio/parts.hpp"
#include "library/library.hpp"

#include <QList>
#include <QObject>
#include <QString>
#include <memory>
#include <optional>

namespace voice {

class Player final : public QObject
{
  Q_OBJECT
  Q_PROPERTY(bool playing READ playing NOTIFY changed)
  Q_PROPERTY(double speed READ speed WRITE set_speed NOTIFY changed)
  Q_PROPERTY(QList<double> speeds READ speeds CONSTANT)
private:
  struct Grip
  {
    double from;
    bool resume;
  };

  audio::Audio& _audio;
  Library& _library;
  std::shared_ptr<audio::Reader> _file;
  std::unique_ptr<audio::Playback> _playback;
  audio::Parts _parts;
  double _position{};
  double _speed{1};
  std::optional<Grip> _grip;

public:
  Player(audio::Audio& audio, Library& library);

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
  Q_INVOKABLE void skip(double seconds);
  Q_INVOKABLE void next_speed();
  Q_INVOKABLE void grab();
  Q_INVOKABLE void drag(double seconds);
  Q_INVOKABLE void let_go();

Q_SIGNALS:
  void changed();
  void jumped();
  void said(const QString& message);

private:
  void _jump(double seconds);
  void _start();
  void _stop();
  void _finish();
  void _fail(const QString& cause);
};

}

#endif
