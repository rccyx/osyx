#include "prompt/line.hpp"

#include "prompt/attempt.hpp"
#include "prompt/prompt.hpp"
#include "prompt/request.hpp"
#include "screen/view.hpp"

#include <QObject>
#include <QQueue>
#include <QString>
#include <QTimer>
#include <QtCore/qtmetamacros.h>
#include <chrono>
#include <memory>
#include <utility>

namespace warden {
namespace {

using std::chrono::milliseconds;

constexpr milliseconds LOOK_AGAIN{250};
constexpr milliseconds FINGER_LIFTED{1000};

}

Line::Line(StartAttempt start_attempt, Look look)
    : _start_attempt(std::move(start_attempt))
    , _look(std::move(look))
{
  _next.setSingleShot(true);
  _watch.setInterval(LOOK_AGAIN);
  connect(&_next, &QTimer::timeout, this, &Line::_open_next);
  connect(&_watch, &QTimer::timeout, this, &Line::_check_view);
}

void Line::add(const Request& request)
{
  _waiting.enqueue(request);
  if (!_prompt) {
    _open_next();
  }
}

void Line::advance()
{
  _watch.stop();
  const bool granted = _prompt && _prompt->is_accepted();
  if (_prompt) {
    _prompt->stop();
    _prompt.release()->deleteLater();
    Q_EMIT left();
  }
  if (granted) {
    _next.start(FINGER_LIFTED);
  }
  else {
    _open_next();
  }
}

void Line::refuse_all()
{
  const auto refused = std::exchange(_waiting, {});
  for (const auto& request : refused) {
    Q_EMIT finished(request.cookie);
  }
  if (_prompt) {
    _prompt->stop();
  }
}

void Line::_open_next()
{
  while (!_waiting.isEmpty() && !_next.isActive()) {
    switch (_look()) {
      case View::in_front:
        _open(_waiting.dequeue());
        return;
      case View::locked:
        _next.start(LOOK_AGAIN);
        return;
      case View::away:
        Q_EMIT finished(_waiting.dequeue().cookie);
        break;
    }
  }
}

void Line::_open(const Request& request)
{
  _current = request;
  _shown = false;
  _prompt = std::make_unique<Prompt>(request, _start_attempt);
  connect(_prompt.get(), &Prompt::shown, this, [this] {
    _shown = true;
    Q_EMIT opened(_prompt.get());
  });
  connect(_prompt.get(), &Prompt::declined, this,
          [this, pid = request.pid] { Q_EMIT declined(pid); });
  connect(_prompt.get(), &Prompt::finished, this,
          [this, cookie = request.cookie] { _finish(cookie); });
  _watch.start();
  _prompt->start();
}

void Line::_check_view()
{
  switch (_look()) {
    case View::in_front:
      break;
    case View::locked:
      _waiting.prepend(_current);
      _prompt->pause();
      _withdraw();
      break;
    case View::away:
      _prompt->pause();
      Q_EMIT finished(_current.cookie);
      _withdraw();
      break;
  }
}

void Line::_withdraw()
{
  _watch.stop();
  if (_shown) {
    Q_EMIT withdrawn();
  }
  else {
    QTimer::singleShot(0, this, &Line::advance);
  }
}

void Line::_finish(const QString& cookie)
{
  _watch.stop();
  Q_EMIT finished(cookie);
  if (!_shown) {
    QTimer::singleShot(0, this, &Line::advance);
  }
}

}
