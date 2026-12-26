#include "progress.hpp"

#include "JobQueue.h"

#include <QtQml/qqml.h>
#include <chrono>

namespace osyx {

namespace {

constexpr qsizetype LOG_LINES = 2000;
constexpr int SECOND_MS = 1000;

} // namespace

Progress* Progress::shared()
{
  Calamares::JobQueue* queue = Calamares::JobQueue::instance();
  if (auto* progress = queue->findChild<Progress*>()) {
    return progress;
  }
  auto* progress = new Progress(queue);
  qmlRegisterSingletonInstance("osyx.install", 1, 0, "Install", progress);
  return progress;
}

Progress::Progress(QObject* parent)
    : QObject(parent)
{
  connect(Calamares::JobQueue::instance(), &Calamares::JobQueue::progress, this,
          &Progress::_advance);
  _listen();
}

double Progress::percent() const
{
  return _percent;
}

QString Progress::step() const
{
  return _step;
}

QString Progress::section() const
{
  return _section;
}

bool Progress::offline() const
{
  return _offline;
}

bool Progress::failed() const
{
  return _failed;
}

bool Progress::skippable() const
{
  return _skippable;
}

int Progress::countdown() const
{
  return _countdown;
}

QStringList Progress::log() const
{
  return _log;
}

void Progress::retry()
{
  _reply(Answer::retry);
}

void Progress::skip()
{
  _reply(Answer::skip);
}

void Progress::stop()
{
  _reply(Answer::stop);
}

void Progress::push(const QStringList& lines)
{
  emit pushed(lines);
}

void Progress::enter(const QString& section)
{
  emit entered(section);
}

void Progress::wait(bool offline)
{
  emit waited(offline);
}

Answer Progress::ask(bool skippable)
{
  emit asked(skippable);
  _answered.acquire();
  return _answer;
}

Answer Progress::pause(std::chrono::seconds length, bool skippable)
{
  const int seconds = int(length.count());
  emit paused(seconds, skippable);
  for (int left = seconds - 1; left >= 0; --left) {
    if (_answered.tryAcquire(1, SECOND_MS)) {
      return _answer;
    }
    emit ticked(left);
  }
  // a press can land right as the time runs out
  return _answered.tryAcquire() ? _answer.load() : Answer::retry;
}

void Progress::_listen()
{
  connect(this, &Progress::pushed, this, [this](const QStringList& lines) {
    _log += lines;
    if (_log.size() > LOG_LINES) {
      _log.remove(0, _log.size() - LOG_LINES);
    }
    emit changed();
  });
  connect(this, &Progress::entered, this, [this](const QString& section) {
    _section = section;
    emit changed();
  });
  connect(this, &Progress::waited, this, [this](bool offline) {
    _offline = offline;
    emit changed();
  });
  connect(this, &Progress::asked, this, [this](bool skippable) {
    _failed = true;
    _skippable = skippable;
    emit changed();
  });
  connect(this, &Progress::paused, this, [this](int seconds, bool skippable) {
    _failed = skippable;
    _skippable = skippable;
    _countdown = seconds;
    emit changed();
  });
  // pause() has to see the last tick's effect before it answers
  connect(this, &Progress::ticked, this, &Progress::_tick,
          Qt::BlockingQueuedConnection);
}

void Progress::_tick(int left)
{
  // an answer already closed it
  if (_countdown == 0) {
    return;
  }
  _countdown = left;
  _failed = _failed && left > 0;
  emit changed();
}

void Progress::_reply(Answer answer)
{
  if (!_failed) {
    return;
  }
  _failed = false;
  _offline = false;
  _countdown = 0;
  _answer = answer;
  _answered.release();
  emit changed();
}

void Progress::_advance(double percent, const QString& step)
{
  _percent = percent;
  if (!step.isEmpty() && step != _step) {
    _step = step;
    _section.clear();
    _log << QStringLiteral("== %1").arg(step);
  }
  emit changed();
}

} // namespace osyx
