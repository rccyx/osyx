#ifndef POWYX_UI_CONTROLLER_HPP
#define POWYX_UI_CONTROLLER_HPP

#include "model/selection.hpp"
#include "ui/deferred.hpp"

#include <QColor>
#include <QElapsedTimer>
#include <QObject>
#include <QString>
#include <QTimer>
#include <optional>

namespace ui {

class Controller final : public QObject
{
  Q_OBJECT
  Q_PROPERTY(QColor confirmColor READ confirmColor NOTIFY confirmColorChanged)
  Q_PROPERTY(QString pendingAction READ pendingAction NOTIFY pendingActionChanged)

  Q_PROPERTY(QString mode READ mode NOTIFY deferredChanged)
  Q_PROPERTY(int duration READ duration NOTIFY deferredChanged)
  Q_PROPERTY(int hours READ hours NOTIFY deferredChanged)
  Q_PROPERTY(int minutes READ minutes NOTIFY deferredChanged)
  Q_PROPERTY(int seconds READ seconds NOTIFY deferredChanged)
  Q_PROPERTY(qint64 nowSeconds READ nowSeconds NOTIFY deferredChanged)
  Q_PROPERTY(QString armedAction READ armedAction NOTIFY deferredChanged)
  Q_PROPERTY(QString task READ task NOTIFY deferredChanged)
  Q_PROPERTY(QString outcome READ outcome NOTIFY deferredChanged)
  Q_PROPERTY(int taskIndex READ taskIndex NOTIFY deferredChanged)
  Q_PROPERTY(QString deferredMessage READ deferredMessage NOTIFY deferredChanged)
  Q_PROPERTY(QVariantList tasks READ tasks NOTIFY tasksChanged)
  Q_PROPERTY(bool hasPlan READ hasPlan NOTIFY deferredChanged)

private:
  Deferred _deferred;
  QTimer _refresh;
  qint64 _now;
  QColor _confirm_color;
  model::Selection _selection;
  QElapsedTimer _clock;
  QTimer _timeout;
  std::optional<model::Action> _chosen;
  bool _closing{};

public:
  explicit Controller(QColor confirm_color, jobs::Store* store = nullptr);

  [[nodiscard]] QColor confirmColor() const;
  void setConfirmColor(const QColor& color);
  [[nodiscard]] QString pendingAction() const;
  [[nodiscard]] std::optional<model::Action> selected() const;

  [[nodiscard]] QString mode() const;
  [[nodiscard]] int duration() const;
  [[nodiscard]] int hours() const;
  [[nodiscard]] int minutes() const;
  [[nodiscard]] int seconds() const;
  [[nodiscard]] qint64 nowSeconds() const;
  [[nodiscard]] QString armedAction() const;
  [[nodiscard]] QString task() const;
  [[nodiscard]] QString outcome() const;
  [[nodiscard]] int taskIndex() const;
  [[nodiscard]] QString deferredMessage() const;
  [[nodiscard]] QVariantList tasks() const;
  [[nodiscard]] bool hasPlan() const;

  Q_INVOKABLE void setMode(const QString& mode);
  Q_INVOKABLE void setDuration(int seconds);
  Q_INVOKABLE void setUnit(int unit, int value);
  Q_INVOKABLE static QString elapsed(qint64 started, qint64 now);
  Q_INVOKABLE void selectTask(const QString& task);
  Q_INVOKABLE void setOutcome(const QString& outcome);
  Q_INVOKABLE void cancelPlan();
  Q_INVOKABLE void activate(const QString& key);
  Q_INVOKABLE void cancel();
  Q_INVOKABLE void finish() const;

Q_SIGNALS:
  void confirmColorChanged();
  void pendingActionChanged();
  void deferredChanged();
  void tasksChanged();
  void closeRequested();

private:
  void _expire();
  void _reset_confirmation();
  void _refresh_deferred();
  void _close();
};

} // namespace ui

#endif // POWYX_UI_CONTROLLER_HPP
