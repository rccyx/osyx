#include "recorder/recorder.hpp"

#include "audio/audio.hpp"
#include "audio/format.hpp"
#include "diagnostic.hpp"
#include "library/library.hpp"
#include "library/take.hpp"
#include "settings/failure.hpp"

#include <QList>
#include <QObject>
#include <QString>
#include <QtTypes>
#include <algorithm>
#include <optional>
#include <ryx/ryx.hpp>
#include <utility>

namespace voice {
namespace {

constexpr auto NO_MIC = "No mic found";
constexpr qsizetype MOST_BARS = 1024;

}

Recorder::Recorder(audio::Audio& audio, Library& library)
    : _audio(audio)
    , _library(library)
{
  connect(&_audio, &audio::Audio::mic_changed, this, &Recorder::_follow_mic);
}

QString Recorder::mic() const
{
  const auto& mic = _audio.mic();
  if (!mic) {
    return NO_MIC;
  }
  return mic->hears() ? mic->name : mic->name + " is muted";
}

bool Recorder::hears() const
{
  const auto& mic = _audio.mic();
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

double Recorder::skipped() const
{
  return static_cast<double>(_skipped);
}

double Recorder::seconds() const
{
  return _take ? _take->seconds() : 0;
}

void Recorder::start()
{
  if (active()) {
    return;
  }
  _library.new_take().match([this](Take& take) { _begin(std::move(take)); },
                            ryx::on<"FolderFailed">(diagnostic::told_by(*this)),
                            ryx::on<"TakeFailed">(diagnostic::told_by(*this)));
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
  else if (_audio.mic()) {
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

void Recorder::_begin(Take take)
{
  _name = take.name();
  _take = std::move(take);
  _wave.clear();
  _skipped = 0;
  _state = State::recording;
  Q_EMIT heard();
  Q_EMIT changed();
  _listen();
}

void Recorder::_listen()
{
  if (!_audio.mic()) {
    _stop_listening(State::paused, NO_MIC);
    return;
  }
  _mic = *_audio.mic();
  _capture = _audio.listen(_mic);
  connect(_capture.get(), &audio::Capture::heard, this, &Recorder::_hear);
  connect(_capture.get(), &audio::Capture::lost, this, &Recorder::_lose_mic);
}

void Recorder::_hear(const audio::Samples& samples)
{
  if (_state != State::recording || !_take) {
    return;
  }
  auto& take = *_take;
  take.add(samples).match([this, &take] { _show_wave(take); },
                          ryx::on<"TakeUnwritten">([this](const auto& failure) {
                            diagnostic::report(failure);
                            _stop_listening(State::paused,
                                            osyx::settings::describe(failure));
                          }));
}

void Recorder::_show_wave(const Take& take)
{
  const auto& bars = take.bars();
  _skipped = std::max<qsizetype>(0, bars.size() - MOST_BARS);
  _wave = bars.sliced(_skipped);
  Q_EMIT heard();
}

void Recorder::_follow_mic()
{
  Q_EMIT mic_changed();
  const auto& mic = _audio.mic();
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

void Recorder::_lose_mic(const QString& cause)
{
  diagnostic::lost("mic", cause);
  const auto next = _state == State::paused ? State::paused : State::mic_gone;
  _stop_listening(next, _mic.name + " is gone, paused");
}

void Recorder::_stop_listening(State next, const QString& reason)
{
  if (_capture) {
    _capture->disconnect(this);
    _capture.release()->deleteLater();
  }
  _state = next;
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
