#ifndef POWER_MENU_DEFERRED_HPP
#define POWER_MENU_DEFERRED_HPP

#include "action/action.hpp"
#include "jobs/plan.hpp"
#include "jobs/store.hpp"
#include "menu/duration.hpp"

#include <QObject>
#include <QString>
#include <QTimer>
#include <QVariantList>
#include <optional>

namespace power {

class Deferred final : public QObject
{
  Q_OBJECT
  Q_PROPERTY(QString mode READ mode NOTIFY changed)
  Q_PROPERTY(int duration READ duration NOTIFY changed)
  Q_PROPERTY(int hours READ hours NOTIFY changed)
  Q_PROPERTY(int minutes READ minutes NOTIFY changed)
  Q_PROPERTY(int seconds READ seconds NOTIFY changed)
  Q_PROPERTY(qint64 nowSeconds READ now_seconds NOTIFY changed)
  Q_PROPERTY(QString armedAction READ armed_action NOTIFY changed)
  Q_PROPERTY(QString task READ task NOTIFY changed)
  Q_PROPERTY(int taskIndex READ task_index NOTIFY changed)
  Q_PROPERTY(QString outcome READ outcome NOTIFY changed)
  Q_PROPERTY(QString message READ message NOTIFY changed)
  Q_PROPERTY(QString waiting READ waiting NOTIFY changed)
  Q_PROPERTY(bool hasPlan READ has_plan NOTIFY changed)
  Q_PROPERTY(QVariantList tasks READ tasks NOTIFY tasksChanged)
private:
  jobs::Store _store;
  QString _mode{"now"};
  Duration _duration;
  QString _task;
  bool _manual_task{};
  jobs::Outcome _outcome{jobs::Outcome::success};
  QString _message;
  QVariantList _tasks;
  std::optional<jobs::Plan> _plan;
  bool _available{true};
  qint64 _now{};
  QTimer _refresh_timer;

public:
  explicit Deferred(jobs::Store store, QObject* parent = nullptr);

  [[nodiscard]] const QString& mode() const;
  [[nodiscard]] int duration() const;
  [[nodiscard]] int hours() const;
  [[nodiscard]] int minutes() const;
  [[nodiscard]] int seconds() const;
  [[nodiscard]] qint64 now_seconds() const;
  [[nodiscard]] QString armed_action() const;
  [[nodiscard]] const QString& task() const;
  [[nodiscard]] int task_index() const;
  [[nodiscard]] QString outcome() const;
  [[nodiscard]] const QString& message() const;
  [[nodiscard]] QString waiting() const;
  [[nodiscard]] bool has_plan() const;
  [[nodiscard]] QVariantList tasks() const;

  Q_INVOKABLE static QString elapsed(qint64 started, qint64 now);
  Q_INVOKABLE void setMode(const QString& mode);
  Q_INVOKABLE void stepMode(int steps);
  Q_INVOKABLE void setDuration(int seconds);
  Q_INVOKABLE void setUnit(int unit, int value);
  Q_INVOKABLE void selectTask(const QString& task);
  Q_INVOKABLE void stepTask(int steps);
  Q_INVOKABLE void setOutcome(const QString& outcome);
  Q_INVOKABLE void cancelPlan();
  [[nodiscard]] bool ready();
  void arm(Action action);
  void stop();

Q_SIGNALS:
  void changed();
  void tasksChanged();
  void retargeted();

private:
  [[nodiscard]] QString _obstacle() const;
  void _edited();
  void _tick();
  void _load();
  void _follow(const jobs::Plan& plan);
  void _pick_newest();
  void _reset();
};

}

#endif
