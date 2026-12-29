#include "recorder/recorder.hpp"

#include "audio/capture/capture.hpp"
#include "audio/format.hpp"
#include "audio/pulse/server.hpp"
#include "library/library.hpp"
#include "library/take.hpp"

#include <QList>
#include <QObject>
#include <QString>
#include <memory>
#include <optional>
#include <utility>

namespace voice {
namespace {

constexpr auto NO_MIC = "No mic found";

}

Recorder::Recorder(audio::pulse::Server& server, Library& library)
    : _server(server)
    , _library(library)
{
  connect(&_server, &audio::pulse::Server::mic_changed, this,
          &Recorder::_follow_mic);
}

QString Recorder::mic() const
{
  const auto& mic = _server.mic();
  if (!mic) {
    return NO_MIC;
  }
  return mic->hears() ? mic->name : mic->name + " is muted";
}

bool Recorder::hears() const
{
  const auto& mic = _server.mic();
  return mic && mic->hears();
}

bool Recorder::active() const
{
  return _state != State::idle;
}

bool Recorder::paused() const
{
  return _state == State::paused || _state == State::mic_gone;
}

const QString& Recorder::name() const
{
  return _name;
}

const QList<float>& Recorder::wave() const
{
  return _wave;
}

double Recorder::seconds() const
{
  return _take ? _take->waveform().seconds : 0;
}

void Recorder::start()
{
  if (active()) {
    return;
  }
  _take = _library.new_take();
  if (!_take) {
    return;
  }
  _name = _take->name();
  _wave.clear();
  _state = State::recording;
  Q_EMIT heard();
  Q_EMIT changed();
  _listen();
}

void Recorder::toggle()
{
  if (!active()) {
    return;
  }
  if (_state == State::recording) {
    _state = State::paused;
  }
  else if (_capture) {
    _state = State::recording;
  }
  else if (_server.mic()) {
    _state = State::recording;
    _listen();
  }
  else {
    Q_EMIT said(NO_MIC);
  }
  Q_EMIT changed();
}

void Recorder::finish()
{
  if (auto take = _end()) {
    _library.save(*std::move(take));
  }
}

void Recorder::discard()
{
  if (auto take = _end()) {
    _library.discard(*std::move(take));
  }
}

void Recorder::_listen()
{
  if (!_server.mic()) {
    _pause(NO_MIC);
    return;
  }
  _mic = *_server.mic();
  _capture = std::make_unique<audio::Capture>(_server, _mic);
  connect(_capture.get(), &audio::Capture::heard, this, &Recorder::_hear);
  connect(_capture.get(), &audio::Capture::lost, this, &Recorder::_lose_mic,
          Qt::QueuedConnection);
}

void Recorder::_hear(const audio::Samples& samples)
{
  if (_state != State::recording || !_take) {
    return;
  }
  if (const auto added = _take->add(samples); !added) {
    _pause("Can't save more: " + added.error());
    return;
  }
  _wave = _take->waveform().bars;
  Q_EMIT heard();
}

void Recorder::_follow_mic()
{
  Q_EMIT mic_changed();
  const auto& mic = _server.mic();
  const bool listening = _capture || _state == State::mic_gone;
  if (!mic || mic->source == _mic.source || !listening) {
    return;
  }
  if (_state == State::mic_gone) {
    _state = State::recording;
  }
  _listen();
  Q_EMIT changed();
  Q_EMIT said("Now recording with " + mic->name);
}

void Recorder::_lose_mic()
{
  const auto next = _state == State::paused ? State::paused : State::mic_gone;
  _pause(_mic.name + " is gone, paused");
  _state = next;
}

void Recorder::_pause(const QString& reason)
{
  if (_capture) {
    _capture.release()->deleteLater();
  }
  _state = State::paused;
  Q_EMIT changed();
  Q_EMIT said(reason);
}

std::optional<Take> Recorder::_end()
{
  _capture.reset();
  if (active()) {
    _state = State::idle;
    Q_EMIT changed();
  }
  return std::exchange(_take, std::nullopt);
}

}
