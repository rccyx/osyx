#include "prompt/prompt.hpp"

#include "prompt/attempt.hpp"
#include "prompt/request.hpp"

#include <QDebug>
#include <QObject>
#include <QString>
#include <QStringList>
#include <QTimer>
#include <QtCore/qtmetamacros.h>
#include <QtLogging>
#include <algorithm>
#include <chrono>
#include <initializer_list>
#include <utility>

namespace warden {
namespace {

using std::chrono::milliseconds;
using std::chrono::seconds;

constexpr seconds SLOWEST_READER{3};
constexpr milliseconds MISS_SHOWN{1500};
constexpr milliseconds ACCEPTED_SHOWN{600};
constexpr milliseconds FIRST_RETRY{300};
constexpr milliseconds LONGEST_RETRY{30'000};
constexpr milliseconds STEADY{10'000};
constexpr milliseconds READER_GONE{4'800};

}

Prompt::Prompt(Request request, StartAttempt start_attempt)
    : _request(std::move(request))
    , _start_attempt(std::move(start_attempt))
    , _pause(FIRST_RETRY)
{
  for (auto* timer : {&_slow, &_retry, &_miss, &_leave}) {
    timer->setSingleShot(true);
  }
  _slow.setInterval(SLOWEST_READER);
  _miss.setInterval(MISS_SHOWN);
  _leave.setInterval(ACCEPTED_SHOWN);
  connect(&_slow, &QTimer::timeout, this, [this] {
    _drop();
    _use_password();
  });
  connect(&_retry, &QTimer::timeout, this, &Prompt::_wait_for_finger);
  connect(&_miss, &QTimer::timeout, this, [this] { _turn(State::finger); });
  connect(&_leave, &QTimer::timeout, this, &Prompt::closeRequested);
}

QString Prompt::icon() const
{
  return _reader ? QStringLiteral("fingerprint") : QStringLiteral("lock");
}

QString Prompt::title() const
{
  return (_request.app.isEmpty() ? QStringLiteral("An app") : _request.app) +
         " needs admin rights";
}

QString Prompt::reason() const
{
  return is_missed() ? QStringLiteral("Didn't catch that, try again")
                     : _request.reason;
}

QString Prompt::placeholder() const
{
  if (is_wrong()) {
    return QStringLiteral("Wrong password, try again");
  }
  return _request.account.isEmpty() ? QStringLiteral("Password")
                                    : "Password for " + _request.account;
}

QStringList Prompt::choices() const
{
  return {};
}

bool Prompt::has_reader() const
{
  return _reader;
}
bool Prompt::is_waiting() const
{
  return _state == State::finger;
}
bool Prompt::is_missed() const
{
  return _state == State::missed;
}
bool Prompt::is_typing() const
{
  return _state == State::password || _state == State::wrong || is_checking();
}
bool Prompt::is_wrong() const
{
  return _state == State::wrong;
}
bool Prompt::is_checking() const
{
  return _state == State::checking;
}
bool Prompt::is_busy() const
{
  return is_checking() || is_accepted() || _state == State::closed;
}
bool Prompt::is_accepted() const
{
  return _state == State::accepted;
}

void Prompt::start()
{
  _slow.start();
  _wait_for_finger();
}

void Prompt::type()
{
  if (is_waiting() || is_missed()) {
    _use_password();
  }
  else if (is_wrong()) {
    _turn(State::password);
  }
}

void Prompt::toggle()
{
  if (is_waiting() || is_missed()) {
    _use_password();
  }
  else {
    back();
  }
}

void Prompt::back()
{
  if (_reader && is_typing() && !is_busy()) {
    _use_finger();
  }
}

void Prompt::submit(const QString& password)
{
  if (is_waiting() || is_missed()) {
    _use_password();
    return;
  }
  if (!is_typing() || is_busy()) {
    return;
  }
  if (password.isEmpty()) {
    _refuse();
    return;
  }
  _turn(State::checking);
  _begin(password);
}

void Prompt::choose(int /*choice*/) {}

void Prompt::cancel()
{
  if (!_finished) {
    Q_EMIT declined();
  }
  stop();
}

void Prompt::stop()
{
  if (_state == State::closed) {
    return;
  }
  _drop();
  _turn(State::closed);
  _finish();
  Q_EMIT closeRequested();
}

void Prompt::pause()
{
  _drop();
  _finished = true;
  _turn(State::closed);
}

void Prompt::_begin(const QString& password)
{
  _drop();
  _ready = false;
  _waited.start();
  _attempt = _start_attempt(_request, password);
  const auto* attempt = _attempt.get();
  connect(attempt, &Attempt::passwordRefused, this, &Prompt::_password_refused);
  connect(attempt, &Attempt::fingerReady, this, &Prompt::_finger_ready);
  connect(attempt, &Attempt::fingerMissed, this, &Prompt::_finger_missed);
  connect(attempt, &Attempt::ended, this, &Prompt::_end);
}

void Prompt::_drop()
{
  _retry.stop();
  _miss.stop();
  if (_attempt) {
    _attempt->disconnect(this);
    _attempt->cancel();
    _attempt.release()->deleteLater();
  }
}

void Prompt::_wait_for_finger()
{
  _begin({});
}

void Prompt::_use_finger()
{
  _pause = FIRST_RETRY;
  _turn(State::finger);
  if (!_attempt) {
    _wait_for_finger();
  }
}

void Prompt::_use_password()
{
  _miss.stop();
  _turn(State::password);
}

void Prompt::_finger_ready()
{
  _ready = true;
  const bool found = !std::exchange(_reader, true);
  if (_state == State::starting) {
    _turn(State::finger);
  }
  else if (found) {
    Q_EMIT viewChanged();
  }
}

void Prompt::_finger_missed()
{
  if (!_ready) {
    return;
  }
  _pause = FIRST_RETRY;
  if (is_typing()) {
    return;
  }
  _turn(State::missed);
  _miss.start();
}

void Prompt::_password_refused()
{
  if (is_checking()) {
    _refuse();
  }
}

void Prompt::_end(bool granted)
{
  const bool checking = is_checking();
  _drop();
  if (granted) {
    _turn(State::accepted);
    _finish();
    _leave.start();
  }
  else if (checking) {
    qWarning() << "warden: the check ended without an answer from pam_unix";
    _refuse();
    if (_reader) {
      _look_again();
    }
  }
  else {
    _look_again();
  }
}

void Prompt::_look_again()
{
  if (_waited.durationElapsed() > STEADY) {
    _pause = FIRST_RETRY;
  }
  if (!_ready && (!_reader || _pause >= READER_GONE)) {
    _reader = false;
    if (is_typing()) {
      Q_EMIT viewChanged();
    }
    else {
      _use_password();
    }
    return;
  }
  if (is_missed()) {
    _turn(State::finger);
  }
  _retry.start(_pause);
  _pause = std::min(_pause * 2, LONGEST_RETRY);
}

void Prompt::_refuse()
{
  _turn(State::wrong);
  Q_EMIT refused();
}

void Prompt::_finish()
{
  if (!_finished) {
    _finished = true;
    Q_EMIT finished();
  }
}

void Prompt::_turn(State state)
{
  const bool opens = _state == State::starting && state != State::closed;
  _slow.stop();
  _state = state;
  Q_EMIT viewChanged();
  if (opens) {
    Q_EMIT shown();
  }
}

}
