#include "player/player.hpp"

#include "audio/audio.hpp"
#include "audio/file.hpp"
#include "audio/parts.hpp"
#include "diagnostic.hpp"
#include "library/library.hpp"

#include <QList>
#include <QObject>
#include <QString>
#include <algorithm>
#include <memory>
#include <optional>
#include <ryx/ryx.hpp>
#include <utility>

namespace voice {

Player::Player(audio::Audio& audio, Library& library)
    : _audio(audio)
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

QList<double> Player::speeds()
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
  _grip.reset();
  _position = 0;
  _speed = 1;
  _library.open_audio().match(
      [this](audio::Reader& file) {
        _file = std::make_shared<audio::Reader>(std::move(file));
      },
      ryx::on<"OpenFailed">(diagnostic::told_by(*this)));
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
  play({
      {.start = 0, .end = length()}
  });
}

void Player::play(const audio::Parts& parts)
{
  if (!_file) {
    return;
  }
  constexpr double AT_THE_END = 0.05;
  if (_position >= parts.back().end - AT_THE_END) {
    _position = parts.front().start;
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

void Player::skip(double seconds)
{
  _jump(position() + seconds);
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

void Player::grab()
{
  const bool resume = playing();
  pause();
  _grip = Grip{.from = _position, .resume = resume};
}

void Player::drag(double seconds)
{
  if (_grip) {
    _jump(_grip->from + seconds);
  }
}

void Player::let_go()
{
  const auto grip = std::exchange(_grip, std::nullopt);
  if (grip && grip->resume && !playing()) {
    play(_parts);
  }
}

void Player::_jump(double seconds)
{
  seek(std::clamp(seconds, 0.0, length()));
  Q_EMIT jumped();
}

void Player::_start()
{
  _stop();
  _playback = _audio.play({.file = _file,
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

void Player::_fail(const QString& cause)
{
  diagnostic::lost("playback", cause);
  pause();
  Q_EMIT said("Can't play sound right now");
}

}
