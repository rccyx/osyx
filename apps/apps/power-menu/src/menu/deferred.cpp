#include "menu/deferred.hpp"

#include "action/action.hpp"
#include "diagnostic.hpp"
#include "jobs/plan.hpp"
#include "jobs/schedule.hpp"
#include "jobs/store.hpp"
#include "menu/duration.hpp"

#include <QDateTime>
#include <QObject>
#include <QString>
#include <QTimer>
#include <QVariantList>
#include <QtCore/qtmetamacros.h>
#include <QtTypes>
#include <algorithm>
#include <array>
#include <cstddef>
#include <iterator>
#include <utility>

namespace power {
namespace {

constexpr Duration FIVE_MINUTES{300};
constexpr std::array MODES{"now", "schedule", "task"};

int _find(const QVariantList& tasks, const QString& id)
{
  for (qsizetype i = 0; i < tasks.size(); ++i) {
    if (tasks.at(i).toMap()["id"].toString() == id) {
      return static_cast<int>(i);
    }
  }
  return -1;
}

qsizetype _wrap(qsizetype place, qsizetype count)
{
  return ((place % count) + count) % count;
}

}

Deferred::Deferred(jobs::Store store, QObject* parent)
    : QObject(parent)
    , _store(std::move(store))
    , _duration(FIVE_MINUTES)
{
  _load();
  _refresh_timer.setInterval(1000);
  connect(&_refresh_timer, &QTimer::timeout, this, &Deferred::_tick);
  _refresh_timer.start();
}

const QString& Deferred::mode() const
{
  return _mode;
}
int Deferred::duration() const
{
  return _duration.total;
}
int Deferred::hours() const
{
  return _duration.hours();
}
int Deferred::minutes() const
{
  return _duration.minutes();
}
int Deferred::seconds() const
{
  return _duration.seconds();
}
qint64 Deferred::now_seconds() const
{
  return _now;
}
QString Deferred::armed_action() const
{
  return _plan ? key(_plan->action) : QString{};
}
const QString& Deferred::task() const
{
  return _task;
}
int Deferred::task_index() const
{
  return _find(_tasks, _task);
}
QString Deferred::outcome() const
{
  return _outcome == jobs::Outcome::failure ? "failure" : "success";
}
const QString& Deferred::message() const
{
  return _message;
}
QString Deferred::waiting() const
{
  if (!_plan || task_index() < 0) {
    return {};
  }
  const auto label = _tasks.at(task_index()).toMap()["label"].toString();
  return "Waiting for " + label +
         (_outcome == jobs::Outcome::failure ? " to fail" : " to work");
}
bool Deferred::has_plan() const
{
  return _plan.has_value();
}
QVariantList Deferred::tasks() const
{
  return _tasks;
}

QString Deferred::elapsed(qint64 started, qint64 now)
{
  return elapsed_text(started, now);
}

void Deferred::setMode(const QString& mode)
{
  if (_plan || mode == _mode || !std::ranges::contains(MODES, mode)) {
    return;
  }
  _mode = mode;
  _manual_task = _manual_task && mode != "task";
  _message.clear();
  _load();
  _edited();
}

void Deferred::stepMode(int steps)
{
  const auto current =
      std::distance(MODES.begin(), std::ranges::find(MODES, _mode));
  const auto next = _wrap(current + steps, std::ssize(MODES));
  setMode(MODES.at(static_cast<std::size_t>(next)));
}

void Deferred::setDuration(int seconds)
{
  if (!_plan && seconds != duration() && seconds >= 0 &&
      seconds <= jobs::LONGEST_WAIT)
  {
    _duration.total = seconds;
    _message.clear();
    _edited();
  }
}

void Deferred::setUnit(int unit, int value)
{
  if (unit < 0 || unit > static_cast<int>(Unit::seconds)) {
    return;
  }
  const auto next =
      _duration.with({.unit = static_cast<Unit>(unit), .value = value});
  if (next) {
    setDuration(next->total);
  }
}

void Deferred::selectTask(const QString& task)
{
  if (!_plan && _find(_tasks, task) >= 0) {
    _task = task;
    _manual_task = true;
    _message.clear();
    _edited();
  }
}

void Deferred::stepTask(int steps)
{
  if (!_tasks.isEmpty()) {
    const auto next = _wrap(task_index() + steps, _tasks.size());
    selectTask(_tasks.at(next).toMap()["id"].toString());
  }
}

void Deferred::setOutcome(const QString& outcome)
{
  if (!_plan && _mode == "task" && outcome != this->outcome()) {
    _outcome =
        outcome == "failure" ? jobs::Outcome::failure : jobs::Outcome::success;
    _message.clear();
    _edited();
  }
}

void Deferred::cancelPlan()
{
  if (!_plan) {
    return;
  }
  const auto cancelled = jobs::disarm(_store, *_plan);
  if (cancelled) {
    _message.clear();
    _load();
  }
  else {
    _message = diagnostic::headline(cancelled.error());
  }
  _edited();
}

bool Deferred::ready()
{
  const auto previous_task = _task;
  const auto previous_mode = _mode;
  _load();
  const bool moved = !_plan && (previous_mode != _mode ||
                                (_mode == "task" && previous_task != _task));
  const auto obstacle = _obstacle();
  if (_available && !moved && obstacle.isEmpty()) {
    return true;
  }
  if (_available && !moved) {
    _message = obstacle;
  }
  _edited();
  return false;
}

void Deferred::arm(Action action)
{
  const bool after_task = _mode == "task";
  const auto armed = jobs::arm(
      _store, {.action = action,
               .duration = _duration.total,
               .task = after_task ? _task : QString{},
               .outcome = after_task ? _outcome : jobs::Outcome::success});
  if (armed) {
    _message.clear();
    _load();
  }
  else {
    _message = armed.error();
  }
  _edited();
}

void Deferred::stop()
{
  _refresh_timer.stop();
}

QString Deferred::_obstacle() const
{
  if (_plan) {
    return "Cancel the pending action first";
  }
  if (_mode == "schedule" && _duration.total == 0) {
    return "Choose a duration";
  }
  if (_mode == "task" && task_index() < 0) {
    return "Select a running task";
  }
  return {};
}

void Deferred::_edited()
{
  Q_EMIT retargeted();
  Q_EMIT tasksChanged();
  Q_EMIT changed();
}

void Deferred::_tick()
{
  const auto previous_tasks = _tasks;
  const auto previous_task = _task;
  const auto previous_mode = _mode;
  _load();
  if (previous_mode != _mode || (_mode == "task" && _task != previous_task)) {
    Q_EMIT retargeted();
  }
  if (previous_tasks != _tasks) {
    Q_EMIT tasksChanged();
  }
  Q_EMIT changed();
}

void Deferred::_load()
{
  _now = QDateTime::currentSecsSinceEpoch();
  const auto tasks = _store.tasks();
  const auto plan = _store.pending();
  _available = tasks && plan;
  if (!_available) {
    _message = tasks ? diagnostic::headline(plan.error())
                     : diagnostic::headline(tasks.error());
    return;
  }
  const bool had_plan = has_plan();
  _tasks = *tasks;
  _plan = *plan;
  if (_plan) {
    _follow(*_plan);
  }
  else if (had_plan) {
    _reset();
  }
  else if (!_manual_task || task_index() < 0) {
    _pick_newest();
  }
}

void Deferred::_follow(const jobs::Plan& plan)
{
  _task = plan.task;
  _outcome = plan.outcome;
  _mode = plan.task.isEmpty() ? "schedule" : "task";
  if (plan.task.isEmpty()) {
    const auto left =
        std::clamp<qint64>(plan.deadline - _now, 0, jobs::LONGEST_WAIT);
    _duration.total = static_cast<int>(left);
  }
}

void Deferred::_pick_newest()
{
  _manual_task = false;
  _task = _tasks.isEmpty() ? QString{} : _tasks.front().toMap()["id"].toString();
}

void Deferred::_reset()
{
  _mode = "now";
  _task.clear();
  _manual_task = false;
  _outcome = jobs::Outcome::success;
  _duration = FIVE_MINUTES;
  _message.clear();
}

}
