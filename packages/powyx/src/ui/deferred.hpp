#ifndef POWYX_UI_DEFERRED_HPP
#define POWYX_UI_DEFERRED_HPP

#include "jobs/store.hpp"

namespace ui {

class Deferred
{
private:
  jobs::Store* _store;
  QString _mode{"now"};
  int _duration{300};
  QString _task;
  bool _manual_task{};
  jobs::Outcome _outcome{jobs::Outcome::success};
  QString _message;
  QVariantList _tasks;
  std::optional<jobs::Plan> _plan;
  bool _available{true};

public:
  explicit Deferred(jobs::Store* store);

  [[nodiscard]] const QString& mode() const;
  [[nodiscard]] int duration() const;
  [[nodiscard]] const QString& task() const;
  [[nodiscard]] const QString& message() const;
  [[nodiscard]] jobs::Outcome outcome() const;
  [[nodiscard]] QVariantList tasks() const;
  [[nodiscard]] QString armed_action() const;
  [[nodiscard]] bool pending() const;
  void set_mode(const QString& mode);
  void set_duration(int seconds);
  void select_task(const QString& task);
  void set_outcome(jobs::Outcome outcome);
  void refresh();
  void cancel();
  [[nodiscard]] bool ready();
  [[nodiscard]] bool arm(model::Action action);

private:
  [[nodiscard]] bool _contains(const QString& task) const;
};

} // namespace ui

#endif
