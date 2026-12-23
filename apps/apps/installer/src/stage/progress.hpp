#ifndef OSYX_PROGRESS_HPP
#define OSYX_PROGRESS_HPP

#include <QObject>
#include <QSemaphore>
#include <QString>
#include <QStringList>
#include <atomic>
#include <chrono>
#include <cstdint>

namespace osyx {

enum class Answer : std::uint8_t
{
  retry,
  skip,
  stop,
};

class Progress final : public QObject
{
  Q_OBJECT
  Q_PROPERTY(double percent READ percent NOTIFY changed)
  Q_PROPERTY(QString step READ step NOTIFY changed)
  Q_PROPERTY(QString section READ section NOTIFY changed)
  Q_PROPERTY(QStringList log READ log NOTIFY changed)
  Q_PROPERTY(bool offline READ offline NOTIFY changed)
  Q_PROPERTY(bool failed READ failed NOTIFY changed)
  Q_PROPERTY(bool skippable READ skippable NOTIFY changed)
  Q_PROPERTY(int countdown READ countdown NOTIFY changed)

private:
  QString _step;
  QString _section;
  QStringList _log;
  QSemaphore _answered;
  std::atomic<Answer> _answer = Answer::stop;
  double _percent = 0;
  bool _offline = false;
  bool _failed = false;
  bool _skippable = false;
  int _countdown = 0;

public:
  explicit Progress(QObject* parent);

  [[nodiscard]] static Progress* shared();

  [[nodiscard]] double percent() const;
  [[nodiscard]] const QString& step() const;
  [[nodiscard]] const QString& section() const;
  [[nodiscard]] const QStringList& log() const;
  [[nodiscard]] bool offline() const;
  [[nodiscard]] bool failed() const;
  [[nodiscard]] bool skippable() const;
  [[nodiscard]] int countdown() const;

  Q_INVOKABLE void retry();
  Q_INVOKABLE void skip();
  Q_INVOKABLE void stop();

  void push(const QStringList& lines);
  void enter(const QString& section);
  void wait(bool offline);
  [[nodiscard]] Answer ask(bool skippable);
  [[nodiscard]] Answer pause(std::chrono::seconds length, bool skippable);

signals:
  void changed();
  void pushed(const QStringList& lines);
  void entered(const QString& section);
  void waited(bool offline);
  void asked(bool skippable);
  void paused(int seconds, bool skippable);
  void ticked(int left);

private:
  void _reply(Answer answer);
  void _listen();
  void _tick(int left);
  void _advance(double percent, const QString& step);
};

}

#endif
