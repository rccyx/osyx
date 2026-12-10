#include "ui/deferred.hpp"

#include "jobs/timer.hpp"

#include <QDateTime>
#include <algorithm>

namespace ui {

Deferred::Deferred(jobs::Store* store)
    : _store(store)
{
  refresh();
}

const QString& Deferred::mode() const
{
  return _mode;
}
int Deferred::duration() const
{
  return _duration;
}
const QString& Deferred::task() const
{
  return _task;
}
const QString& Deferred::message() const
{
  return _message;
}
jobs::Outcome Deferred::outcome() const
{
  return _outcome;
}
QVariantList Deferred::tasks() const
{
  return _tasks;
}
bool Deferred::pending() const
{
  return _plan.has_value();
}
QString Deferred::armed_action() const
{
  return _plan ? QString::fromUtf8(model::ACTIONS.at(model::index(_plan->action)).key) : QString{};
}
bool Deferred::_contains(const QString& task) const
{
  return std::any_of(_tasks.begin(), _tasks.end(), [&task](const QVariant& entry) {
    return entry.toMap().value("id").toString() == task;
  });
}

void Deferred::set_mode(const QString& mode)
{
  if (!_plan && (mode == "now" || mode == "schedule" || mode == "task")) {
    _mode = mode;
    if (mode == "task") {
      _manual_task = false;
    }
    _message.clear();
    refresh();
  }
}

void Deferred::set_duration(int seconds)
{
  if (!_plan && seconds >= 0 && seconds <= 86399) {
    _duration = seconds;
    _message.clear();
  }
}

void Deferred::select_task(const QString& task)
{
  if (!_plan && _contains(task)) {
    _task = task;
    _manual_task = true;
    _message.clear();
  }
}

void Deferred::set_outcome(jobs::Outcome outcome)
{
  if (!_plan) {
    _outcome = outcome;
    _message.clear();
  }
}

void Deferred::refresh()
{
  if (_store == nullptr) {
    return;
  }
  const auto entries = _store->tasks();
  const auto plan = _store->pending();
  _available = entries.has_value() && plan.has_value();
  if (!entries || !plan) {
    _message = QString::fromStdString((!entries ? entries.error() : plan.error()).message);
    return;
  }
  _tasks = *entries;
  const bool previous = pending();
  _plan = *plan;
  if (_plan) {
    _mode = _plan->task.isEmpty() ? "schedule" : "task";
    _task = _plan->task;
    _outcome = _plan->outcome;
    if (_mode == "schedule") {
      _duration = static_cast<int>(
          std::clamp<qint64>(_plan->deadline - QDateTime::currentSecsSinceEpoch(), 0, 86399));
    }
  }
  else if (previous) {
    _mode = "now";
    _task.clear();
    _manual_task = false;
    _outcome = jobs::Outcome::success;
    _duration = 300;
    _message.clear();
  }
  else if (!_manual_task || !_contains(_task)) {
    _manual_task = false;
    _task = _tasks.isEmpty() ? QString{} : _tasks.front().toMap().value("id").toString();
  }
}

void Deferred::cancel()
{
  if (!_plan || _store == nullptr) {
    return;
  }
  const auto plan = *_plan;
  const auto cancelled = _store->cancel(plan.id);
  if (!cancelled) {
    _message = QString::fromStdString(cancelled.error().message);
    return;
  }
  if (plan.task.isEmpty()) {
    jobs::stop_timer(plan.id);
  }
  _message.clear();
  refresh();
}

bool Deferred::ready()
{
  const auto previous_task = _task;
  const auto previous_mode = _mode;
  refresh();
  if (!_available) {
    return false;
  }
  if (_plan) {
    _message = "Cancel the pending action first";
    return false;
  }
  if (previous_mode != _mode || (_mode == "task" && previous_task != _task)) {
    return false;
  }
  if (_mode == "now") {
    return true;
  }
  if (_store == nullptr) {
    _message = "Deferred actions unavailable";
    return false;
  }
  if (_mode == "schedule" && _duration == 0) {
    _message = "Choose a duration";
    return false;
  }
  if (_mode == "task" && !_contains(_task)) {
    _message = "Select a running task";
    return false;
  }
  return true;
}

bool Deferred::arm(model::Action action)
{
  if (_store == nullptr || !ready() || _mode == "now") {
    return false;
  }
  jobs::Plan plan{.id = jobs::identifier(), .action = action, .task = {}, .deadline = 0};
  if (_mode == "schedule") {
    const auto due = jobs::deadline(_duration);
    if (!due) {
      _message = QString::fromStdString(due.error().message);
      return false;
    }
    plan.deadline = *due;
  }
  else {
    plan.task = _task;
    plan.outcome = _outcome;
  }
  const auto saved = _store->arm(plan);
  if (!saved) {
    _message = QString::fromStdString(saved.error().message);
    return false;
  }
  if (_mode == "schedule") {
    const auto started = jobs::start_timer(plan);
    if (!started) {
      const auto cancelled = _store->cancel(plan.id);
      _message = QString::fromStdString(started.error().message + ": " + started.error().detail);
      if (!cancelled) {
        _message += "; cancellation failed";
      }
      return false;
    }
  }
  _message.clear();
  refresh();
  return true;
}

} // namespace ui
