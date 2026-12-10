#include "ui/controller.hpp"

#include <QCoreApplication>
#include <QDateTime>
#include <algorithm>
#include <chrono>

namespace ui {

Controller::Controller(QColor confirm_color, jobs::Store* store)
    : _deferred(store)
    , _now(QDateTime::currentSecsSinceEpoch())
    , _confirm_color(confirm_color)
{
  _clock.start();
  _timeout.setSingleShot(true);
  _timeout.setTimerType(Qt::PreciseTimer);
  _timeout.setInterval(model::CONFIRM_TIMEOUT);
  connect(&_timeout, &QTimer::timeout, this, &Controller::_expire);
  if (store != nullptr) {
    _refresh.setInterval(1000);
    connect(&_refresh, &QTimer::timeout, this, &Controller::_refresh_deferred);
    _refresh.start();
  }
}

QColor Controller::confirmColor() const
{
  return _confirm_color;
}

void Controller::setConfirmColor(const QColor& color)
{
  if (color == _confirm_color) {
    return;
  }
  _confirm_color = color;
  Q_EMIT confirmColorChanged();
}

QString Controller::pendingAction() const
{
  // keep the confirmation highlight visible throughout the exit animation.
  const auto pending = _chosen ? _chosen : _selection.pending();
  if (pending && model::ACTIONS.at(model::index(*pending)).confirmation) {
    return QString::fromUtf8(model::ACTIONS.at(model::index(*pending)).key);
  }
  return {};
}

std::optional<model::Action> Controller::selected() const
{
  return _chosen;
}

QString Controller::mode() const
{
  return _deferred.mode();
}
int Controller::duration() const
{
  return _deferred.duration();
}
int Controller::hours() const
{
  return duration() / 3600;
}
int Controller::minutes() const
{
  return (duration() / 60) % 60;
}
int Controller::seconds() const
{
  return duration() % 60;
}
qint64 Controller::nowSeconds() const
{
  return _now;
}
QString Controller::armedAction() const
{
  return _deferred.armed_action();
}
QString Controller::elapsed(qint64 started, qint64 now)
{
  const auto span = started > 0 ? std::max<qint64>(0, now - started) : 0;
  const auto elapsed_hours = span / 3600;
  const auto elapsed_minutes = (span / 60) % 60;
  return (elapsed_hours > 0 ? QString::number(elapsed_hours) + "h " : QString{}) +
         QString::number(elapsed_minutes) + "m " + QString::number(span % 60) + "s";
}
QString Controller::task() const
{
  return _deferred.task();
}
QString Controller::outcome() const
{
  return _deferred.outcome() == jobs::Outcome::failure ? "failure" : "success";
}
int Controller::taskIndex() const
{
  const auto entries = tasks();
  for (qsizetype index = 0; index < entries.size(); ++index) {
    if (entries.at(index).toMap().value("id").toString() == task()) {
      return static_cast<int>(index);
    }
  }
  return -1;
}
QString Controller::deferredMessage() const
{
  return _deferred.message();
}
QVariantList Controller::tasks() const
{
  return _deferred.tasks();
}
bool Controller::hasPlan() const
{
  return _deferred.pending();
}

void Controller::_reset_confirmation()
{
  _selection = model::Selection{};
  _timeout.stop();
  Q_EMIT pendingActionChanged();
}

void Controller::_refresh_deferred()
{
  _now = QDateTime::currentSecsSinceEpoch();
  const auto before = tasks();
  const auto previous_task = task();
  const auto previous_mode = mode();
  _deferred.refresh();
  // Refresh may change mode and task selection through the shared store.
  // cppcheck-suppress knownConditionTrueFalse
  if (previous_mode != mode() || (mode() == "task" && task() != previous_task)) {
    _reset_confirmation();
  }
  // refresh changes the stored task collection.
  // cppcheck-suppress knownConditionTrueFalse
  if (before != tasks()) {
    Q_EMIT tasksChanged();
  }
  Q_EMIT deferredChanged();
}

void Controller::setMode(const QString& mode)
{
  if (!_closing && !hasPlan() && mode != _deferred.mode()) {
    _reset_confirmation();
    _deferred.set_mode(mode);
    Q_EMIT tasksChanged();
    Q_EMIT deferredChanged();
  }
}

void Controller::setDuration(int seconds)
{
  if (!_closing && !hasPlan() && seconds != duration()) {
    _reset_confirmation();
    _deferred.set_duration(seconds);
    Q_EMIT deferredChanged();
  }
}

void Controller::setUnit(int unit, int value)
{
  if (unit == 0 && value >= 0 && value < 24) {
    setDuration((value * 3600) + (duration() % 3600));
  }
  else if (unit == 1 && value >= 0 && value < 60) {
    setDuration((hours() * 3600) + (value * 60) + seconds());
  }
  else if (unit == 2 && value >= 0 && value < 60) {
    setDuration(duration() - seconds() + value);
  }
}

void Controller::selectTask(const QString& task)
{
  if (!_closing && !hasPlan()) {
    _reset_confirmation();
    _deferred.select_task(task);
    Q_EMIT deferredChanged();
  }
}

void Controller::setOutcome(const QString& outcome)
{
  if (!_closing && !hasPlan() && mode() == "task" &&
      (outcome == "success" || outcome == "failure") && outcome != this->outcome())
  {
    _reset_confirmation();
    _deferred.set_outcome(outcome == "failure" ? jobs::Outcome::failure : jobs::Outcome::success);
    Q_EMIT deferredChanged();
  }
}

void Controller::cancelPlan()
{
  if (!_closing) {
    _reset_confirmation();
    _deferred.cancel();
    Q_EMIT tasksChanged();
    Q_EMIT deferredChanged();
  }
}

void Controller::activate(const QString& key)
{
  if (_closing || hasPlan()) {
    return;
  }
  if (!_deferred.ready()) {
    _reset_confirmation();
    Q_EMIT tasksChanged();
    Q_EMIT deferredChanged();
    return;
  }

  const auto* const action = std::find_if(
      model::ACTIONS.begin(), model::ACTIONS.end(),
      [&key](const model::ActionSpec& spec) { return key == QString::fromUtf8(spec.key); });
  if (action == model::ACTIONS.end()) {
    return;
  }

  const auto previous = pendingAction();
  _chosen = _selection.activate(action->action, std::chrono::milliseconds(_clock.elapsed()));
  // selection state changed in the preceding activate call.
  // cppcheck-suppress knownConditionTrueFalse
  if (pendingAction() != previous) {
    Q_EMIT pendingActionChanged();
  }
  if (_chosen) {
    if (_deferred.mode() != "now") {
      const auto action_ok = _deferred.arm(*_chosen);
      _chosen.reset();
      _reset_confirmation();
      Q_EMIT tasksChanged();
      Q_EMIT deferredChanged();
      if (!action_ok) {
        return;
      }
    }
    _close();
    return;
  }

  _timeout.start();
}

void Controller::cancel()
{
  if (!_closing) {
    _close();
  }
}

void Controller::finish() const
{
  if (_closing) {
    QCoreApplication::quit();
  }
}

void Controller::_expire()
{
  const auto previous = pendingAction();
  _selection.expire(std::chrono::milliseconds(_clock.elapsed()));
  // selection state may have changed in the preceding expire call.
  // cppcheck-suppress knownConditionTrueFalse
  if (pendingAction() != previous) {
    Q_EMIT pendingActionChanged();
  }
}

void Controller::_close()
{
  _closing = true;
  _timeout.stop();
  _refresh.stop();
  Q_EMIT closeRequested();
}

} // namespace ui
