#ifndef WARDEN_GPG_SESSION_HPP
#define WARDEN_GPG_SESSION_HPP

#include "gpg/entry.hpp"
#include "gpg/question.hpp"
#include "screen/view.hpp"
#include "settings/live_theme.hpp"
#include "window/box.hpp"

#include <QObject>
#include <QTimer>

namespace warden::gpg {

class Session final : public QObject
{
  Q_OBJECT
private:
  Look _look;
  int _gpg;
  Entry _entry;
  Box _box;
  QTimer _watch;

public:
  struct Screen
  {
    Look look;
    int gpg;
  };

  Session(osyx::settings::LiveTheme& theme, Screen screen);

  [[nodiscard]] Entry& entry();
  [[nodiscard]] const Box& box() const;
  [[nodiscard]] Answer ask(const Question& question);
  void finish();

Q_SIGNALS:
  void closed();

private:
  void _check_view();
};

}

#endif
