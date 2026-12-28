#include "menu/menu.hpp"

#include "action/action.hpp"
#include "menu/deferred.hpp"
#include "menu/selection.hpp"

#include <QColor>
#include <QObject>
#include <QString>
#include <QTimer>
#include <QtCore/qtmetamacros.h>
#include <chrono>
#include <optional>

namespace power {

Menu::Menu(const MenuConfig& config, QObject* parent)
    : QObject(parent)
    , _deferred(config.store)
    , _can_hibernate(config.can_hibernate)
    , _confirm(config.confirm)
{
  _clock.start();
  _timeout.setSingleShot(true);
  _timeout.setTimerType(Qt::PreciseTimer);
  _timeout.setInterval(CONFIRM_TIMEOUT);
  connect(&_timeout, &QTimer::timeout, this, &Menu::_expire);
  connect(&_deferred, &Deferred::retargeted, this, &Menu::_reset_confirmation);
}

Deferred* Menu::deferred()
{
  return &_deferred;
}
bool Menu::can_hibernate() const
{
  return _can_hibernate;
}
QColor Menu::confirm_color() const
{
  return _confirm;
}
QString Menu::pending_action() const
{
  const auto pending = _chosen ? _chosen : _selection.pending();
  return pending && needs_confirmation(*pending) ? key(*pending) : QString{};
}
std::optional<Action> Menu::selected() const
{
  return _chosen;
}

void Menu::set_confirm_color(const QColor& color)
{
  if (color != _confirm) {
    _confirm = color;
    Q_EMIT confirmColorChanged();
  }
}

void Menu::activate(const QString& name)
{
  const auto action = find_action(name);
  if (_closing || !action || _deferred.has_plan() || !_deferred.ready()) {
    return;
  }
  const auto previous = pending_action();
  const std::chrono::milliseconds now(_clock.elapsed());
  const auto confirmed = _selection.activate(*action, now);
  if (confirmed) {
    _finish_with(*confirmed);
    return;
  }
  _timeout.start();
  if (pending_action() != previous) {
    Q_EMIT pendingActionChanged();
  }
}

void Menu::cancel()
{
  if (!_closing) {
    _close();
  }
}

void Menu::_finish_with(Action action)
{
  if (_deferred.mode() == "now") {
    _chosen = action;
    Q_EMIT pendingActionChanged();
    _close();
  }
  else if (_deferred.arm(action)) {
    _close();
  }
}

void Menu::_expire()
{
  const auto previous = pending_action();
  _selection.expire(std::chrono::milliseconds(_clock.elapsed()));
  if (pending_action() != previous) {
    Q_EMIT pendingActionChanged();
  }
}

void Menu::_reset_confirmation()
{
  _selection = Selection{};
  _timeout.stop();
  Q_EMIT pendingActionChanged();
}

void Menu::_close()
{
  _closing = true;
  _timeout.stop();
  _deferred.stop();
  Q_EMIT closeRequested();
}

}
