#ifndef POWER_MENU_MENU_HPP
#define POWER_MENU_MENU_HPP

#include "action/action.hpp"
#include "jobs/store.hpp"
#include "menu/deferred.hpp"
#include "menu/selection.hpp"

#include <QColor>
#include <QElapsedTimer>
#include <QObject>
#include <QString>
#include <QTimer>
#include <optional>

namespace power {

struct MenuConfig
{
  QColor confirm;
  bool can_hibernate{};
  jobs::Store store;
};

class Menu final : public QObject
{
  Q_OBJECT
  Q_PROPERTY(power::Deferred* deferred READ deferred CONSTANT)
  Q_PROPERTY(bool canHibernate READ can_hibernate CONSTANT)
  Q_PROPERTY(QColor confirmColor READ confirm_color NOTIFY confirmColorChanged)
  Q_PROPERTY(QString pendingAction READ pending_action NOTIFY pendingActionChanged)
private:
  Deferred _deferred;
  bool _can_hibernate;
  QColor _confirm;
  Selection _selection;
  std::optional<Action> _chosen;
  bool _closing{};
  QElapsedTimer _clock;
  QTimer _timeout;

public:
  explicit Menu(const MenuConfig& config, QObject* parent = nullptr);

  [[nodiscard]] Deferred* deferred();
  [[nodiscard]] bool can_hibernate() const;
  [[nodiscard]] QColor confirm_color() const;
  [[nodiscard]] QString pending_action() const;
  [[nodiscard]] std::optional<Action> selected() const;

  void set_confirm_color(const QColor& color);
  Q_INVOKABLE void activate(const QString& name);
  Q_INVOKABLE void cancel();

Q_SIGNALS:
  void confirmColorChanged();
  void pendingActionChanged();
  void closeRequested();

private:
  void _finish_with(Action action);
  void _expire();
  void _reset_confirmation();
  void _close();
};

}

#endif
