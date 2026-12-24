#ifndef OSYX_PROGRESS_HPP
#define OSYX_PROGRESS_HPP

#include <QObject>
#include <QSemaphore>
#include <QString>
#include <QStringList>
#include <atomic>
#include <chrono>

namespace osyx {

enum class Answer {
  retry,
  skip,
  stop,
};

// lives on the ui thread. stages run on calamares' job thread and only reach
// it through queued signals and ask()
class Progress final : public QObject
{
  Q_OBJECT
  Q_PROPERTY(double percent READ percent NOTIFY changed)
  Q_PROPERTY(QString step READ step NOTIFY changed)
  Q_PROPERTY(QString section READ section NOTIFY changed)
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
  // one for all stages, owned by calamares' job queue
  [[nodiscard]] static Progress* shared();

  [[nodiscard]] double percent() const;
  [[nodiscard]] QString step() const;
  [[nodiscard]] QString section() const;
  [[nodiscard]] bool offline() const;
  [[nodiscard]] bool failed() const;
  [[nodiscard]] bool skippable() const;
  // seconds until the next try, 0 when it isn't waiting for one
  [[nodiscard]] int countdown() const;

  [[nodiscard]] Q_INVOKABLE QStringList log() const;
  Q_INVOKABLE void retry();
  Q_INVOKABLE void skip();
  Q_INVOKABLE void stop();

  // from the job thread
  void push(const QStringList& lines);
  void enter(const QString& section);
  void wait(bool offline);
  [[nodiscard]] Answer ask(bool skippable);
  // counts down to a retry. a skippable step can be answered before that
  [[nodiscard]] Answer pause(std::chrono::seconds length, bool skippable);

signals:
  void changed();
  // the job thread emits these, the ui thread handles them
  void pushed(const QStringList& lines);
  void entered(const QString& section);
  void waited(bool offline);
  void asked(bool skippable);
  void paused(int seconds, bool skippable);
  void ticked(int left);

private:
  explicit Progress(QObject* parent);
  void _reply(Answer answer);
  void _listen();
  void _tick(int left);
  void _advance(double percent, const QString& step);
};

} // namespace osyx

#endif
