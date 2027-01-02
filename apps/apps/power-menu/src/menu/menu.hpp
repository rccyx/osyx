#ifndef POWER_MENU_MENU_HPP
#define POWER_MENU_MENU_HPP

#include "action/action.hpp"
#include "jobs/store.hpp"
#include "menu/deferred.hpp"
#include "menu/selection.hpp"

#include <QElapsedTimer>
#include <QObject>
#include <QString>
#include <QTimer>
#include <QVariantList>
#include <optional>

namespace power {

struct MenuConfig
{
  bool can_hibernate{};
  jobs::Store store;
};

class Menu final : public QObject
{
  Q_OBJECT
  Q_PROPERTY(power::Deferred* deferred READ deferred CONSTANT)
  Q_PROPERTY(QVariantList actions READ actions CONSTANT)
  Q_PROPERTY(int confirmTime READ confirm_time CONSTANT)
  Q_PROPERTY(QString pendingAction READ pending_action NOTIFY pendingActionChanged)
private:
  Deferred _deferred;
  bool _can_hibernate;
  Selection _selection;
  std::optional<Action> _chosen;
  bool _closing{};
  QElapsedTimer _clock;
  QTimer _timeout;

public:
  explicit Menu(const MenuConfig& config, QObject* parent = nullptr);

  [[nodiscard]] Deferred* deferred();
  [[nodiscard]] QVariantList actions() const;
  [[nodiscard]] static int confirm_time();
  [[nodiscard]] QString pending_action() const;
  [[nodiscard]] std::optional<Action> selected() const;

  Q_INVOKABLE void activate(const QString& name);
  Q_INVOKABLE void takeBack();
  Q_INVOKABLE void back();

Q_SIGNALS:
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
