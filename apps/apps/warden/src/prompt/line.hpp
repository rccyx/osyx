#ifndef WARDEN_PROMPT_LINE_HPP
#define WARDEN_PROMPT_LINE_HPP

#include "prompt/attempt.hpp"
#include "prompt/prompt.hpp"
#include "prompt/request.hpp"
#include "screen/view.hpp"

#include <QObject>
#include <QQueue>
#include <QString>
#include <QTimer>
#include <memory>

namespace warden {

class Line final : public QObject
{
  Q_OBJECT
private:
  StartAttempt _start_attempt;
  Look _look;
  QQueue<Request> _waiting;
  Request _current;
  std::unique_ptr<Prompt> _prompt;
  QTimer _next;
  QTimer _watch;
  bool _shown{false};

public:
  Line(StartAttempt start_attempt, Look look);

  void add(const Request& request);
  void advance();
  void refuse_all();

Q_SIGNALS:
  void opened(warden::Prompt* prompt);
  void declined(const QString& pid);
  void finished(const QString& cookie);
  void withdrawn();
  void left();

private:
  void _open_next();
  void _open(const Request& request);
  void _check_view();
  void _withdraw();
  void _finish(const QString& cookie);
};

}

#endif
