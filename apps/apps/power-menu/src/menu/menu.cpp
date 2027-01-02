#include "menu/menu.hpp"

#include "action/action.hpp"
#include "menu/deferred.hpp"
#include "menu/selection.hpp"

#include <QObject>
#include <QString>
#include <QTimer>
#include <QVariantList>
#include <QVariantMap>
#include <QtCore/qtmetamacros.h>
#include <chrono>
#include <optional>

namespace power {

Menu::Menu(const MenuConfig& config, QObject* parent)
    : QObject(parent)
    , _deferred(config.store)
    , _can_hibernate(config.can_hibernate)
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
QVariantList Menu::actions() const
{
  QVariantList actions;
  for (const auto& spec : ACTIONS) {
    if (_can_hibernate || spec.action != Action::hibernate) {
      actions.push_back(QVariantMap{
          {"action", QString::fromLatin1(spec.key)  },
          {"label",  QString::fromLatin1(spec.label)}
      });
    }
  }
  return actions;
}
int Menu::confirm_time()
{
  return static_cast<int>(CONFIRM_TIMEOUT.count());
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

void Menu::takeBack()
{
  if (!_closing && _selection.pending()) {
    _reset_confirmation();
  }
}

void Menu::back()
{
  if (_selection.pending()) {
    takeBack();
  }
  else if (!_closing) {
    _close();
  }
}

void Menu::_finish_with(Action action)
{
  if (_deferred.mode() != "now") {
    _deferred.arm(action);
    return;
  }
  _chosen = action;
  Q_EMIT pendingActionChanged();
  _close();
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
