#include "player/player.hpp"

#include "audio/file/reader.hpp"
#include "audio/parts.hpp"
#include "audio/playback/playback.hpp"
#include "audio/pulse/server.hpp"
#include "diagnostic.hpp"
#include "library/library.hpp"

#include <QList>
#include <QObject>
#include <QString>
#include <algorithm>
#include <memory>
#include <ryx/ryx.hpp>
#include <utility>

namespace voice {

Player::Player(audio::pulse::Server& server, Library& library)
    : _server(server)
    , _library(library)
{
}

bool Player::playing() const
{
  return _playback != nullptr;
}

double Player::speed() const
{
  return _speed;
}

QList<double> Player::speeds() const
{
  return {1, 1.5, 2};
}

double Player::length() const
{
  return _file ? _file->seconds() : 0;
}

double Player::position() const
{
  return _playback ? _playback->position() : _position;
}

void Player::load()
{
  _stop();
  _file.reset();
  _position = 0;
  _speed = 1;
  ryx::run<"OpenFailed">([this] { return _library.open_audio(); })
      .msg<"can't open it">()
      .match(
          [this](audio::Reader& file) {
            _file = std::make_shared<audio::Reader>(std::move(file));
          },
          ryx::on<"OpenFailed">(diagnostic::tells(
              [this](const QString& message) { Q_EMIT said(message); })));
  Q_EMIT changed();
}

void Player::begin()
{
  load();
  toggle();
}

void Player::toggle()
{
  if (playing()) {
    pause();
    return;
  }
  constexpr double AT_THE_END = 0.05;
  if (_position >= length() - AT_THE_END) {
    _position = 0;
  }
  play({
      {.start = 0, .end = length()}
  });
}

void Player::play(const audio::Parts& parts)
{
  if (!_file) {
    return;
  }
  _parts = parts;
  _start();
}

void Player::pause()
{
  if (!playing()) {
    return;
  }
  _position = position();
  _stop();
  Q_EMIT changed();
}

void Player::seek(double seconds)
{
  _position = seconds;
  if (playing()) {
    _start();
  }
}

void Player::jump(double seconds)
{
  seek(std::clamp(seconds, 0.0, length()));
  Q_EMIT jumped();
}

void Player::set_speed(double speed)
{
  if (speed == _speed) {
    return;
  }
  const auto now = position();
  _speed = speed;
  seek(now);
  Q_EMIT changed();
}

void Player::next_speed()
{
  const auto all = speeds();
  set_speed(all.at((all.indexOf(_speed) + 1) % all.size()));
}

void Player::_start()
{
  _stop();
  _playback = std::make_unique<audio::Playback>(
      _server, audio::Track{.file = _file,
                            .parts = audio::remaining(_parts, _position),
                            .speed = _speed});
  connect(_playback.get(), &audio::Playback::finished, this, &Player::_finish);
  connect(_playback.get(), &audio::Playback::lost, this, &Player::_fail);
  Q_EMIT changed();
}

void Player::_stop()
{
  if (_playback) {
    _playback->disconnect(this);
    _playback->stop();
    _playback.release()->deleteLater();
  }
}

void Player::_finish()
{
  _stop();
  _position = _parts.back().end;
  Q_EMIT changed();
}

void Player::_fail()
{
  pause();
  Q_EMIT said("Can't play sound right now");
}

}
