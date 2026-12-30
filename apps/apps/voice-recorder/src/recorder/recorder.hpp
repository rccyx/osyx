#ifndef VOICE_RECORDER_RECORDER_HPP
#define VOICE_RECORDER_RECORDER_HPP

#include "audio/audio.hpp"
#include "audio/format.hpp"
#include "library/library.hpp"
#include "library/take.hpp"

#include <QList>
#include <QObject>
#include <QString>
#include <QtTypes>
#include <cstdint>
#include <memory>
#include <optional>

namespace voice {

class Recorder final : public QObject
{
  Q_OBJECT
  Q_PROPERTY(QString mic READ mic NOTIFY mic_changed)
  Q_PROPERTY(bool hears READ hears NOTIFY mic_changed)
  Q_PROPERTY(bool active READ active NOTIFY changed)
  Q_PROPERTY(bool paused READ paused NOTIFY changed)
  Q_PROPERTY(QString name READ name NOTIFY changed)
  Q_PROPERTY(QList<float> wave READ wave NOTIFY heard)
  Q_PROPERTY(double skipped READ skipped NOTIFY heard)
private:
  enum class State : std::uint8_t
  {
    idle,
    recording,
    paused,
    mic_gone,
  };

  audio::Audio& _audio;
  Library& _library;
  std::optional<Take> _take;
  std::unique_ptr<audio::Capture> _capture;
  audio::Mic _mic;
  State _state{State::idle};
  QString _name;
  QList<float> _wave;
  qsizetype _skipped{};

public:
  Recorder(audio::Audio& audio, Library& library);

  [[nodiscard]] QString mic() const;
  [[nodiscard]] bool hears() const;
  [[nodiscard]] bool active() const;
  [[nodiscard]] bool paused() const;
  [[nodiscard]] const QString& name() const;
  [[nodiscard]] const QList<float>& wave() const;
  [[nodiscard]] double skipped() const;

  Q_INVOKABLE [[nodiscard]] double seconds() const;
  Q_INVOKABLE void start();
  Q_INVOKABLE void toggle();
  Q_INVOKABLE void finish();
  Q_INVOKABLE void discard();

Q_SIGNALS:
  void mic_changed();
  void changed();
  void heard();
  void said(const QString& message);

private:
  void _begin(Take take);
  void _listen();
  void _hear(const audio::Samples& samples);
  void _show_wave(const Take& take);
  void _follow_mic();
  void _lose_mic(const QString& cause);
  void _stop_listening(State next, const QString& reason);
  [[nodiscard]] std::optional<Take> _end();
};

}

#endif
