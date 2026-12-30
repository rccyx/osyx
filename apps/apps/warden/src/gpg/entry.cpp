#include "gpg/entry.hpp"

#include "gpg/question.hpp"

#include <QString>
#include <QStringList>
#include <QtCore/qtmetamacros.h>
#include <utility>

namespace warden::gpg {

QString Entry::icon() const
{
  return QStringLiteral("key");
}

QString Entry::title() const
{
  return gpg::title(_question);
}

QString Entry::reason() const
{
  return gpg::reason(_question);
}

QString Entry::placeholder() const
{
  switch (_state) {
    case State::again:
      return QStringLiteral("Type it again");
    case State::differs:
      return QStringLiteral("They don't match, start over");
    default:
      return gpg::placeholder(_question);
  }
}

QStringList Entry::choices() const
{
  return gpg::choices(_question);
}

bool Entry::is_waiting() const
{
  return false;
}
bool Entry::is_missed() const
{
  return is_wrong() && !_question.error.isEmpty();
}
bool Entry::is_typing() const
{
  return _question.kind == Kind::password;
}
bool Entry::is_wrong() const
{
  return _state == State::wrong || _state == State::differs;
}
bool Entry::is_checking() const
{
  return _state == State::answered;
}
bool Entry::is_busy() const
{
  return is_checking() || is_accepted() || _state == State::closed;
}
bool Entry::is_accepted() const
{
  return _state == State::accepted;
}

void Entry::ask(const Question& question)
{
  _question = question;
  _answer = {};
  start_over();
}

void Entry::start_over()
{
  _first.clear();
  if (_question.kind != Kind::password) {
    _turn(State::choosing);
  }
  else if (_question.error.isEmpty()) {
    _turn(State::first);
  }
  else {
    _refuse(State::wrong);
  }
}

void Entry::finish()
{
  if (_state != State::closed) {
    _turn(State::accepted);
  }
  Q_EMIT closeRequested();
}

Answer Entry::take_answer()
{
  return std::exchange(_answer, {});
}

void Entry::type()
{
  if (is_wrong()) {
    _turn(State::first);
  }
}

void Entry::toggle() {}

void Entry::back() {}

void Entry::submit(const QString& password)
{
  if (!is_typing() || is_busy()) {
    return;
  }
  if (_question.repeat) {
    _submit_new(password);
  }
  else if (password.isEmpty()) {
    _refuse(State::wrong);
  }
  else {
    _reply({.reply = Reply::yes, .password = password.toUtf8()});
  }
}

void Entry::choose(int choice)
{
  if (_state != State::choosing) {
    return;
  }
  const bool cancels = _question.no.isEmpty() && _question.kind == Kind::choice;
  const auto other = cancels ? Reply::cancelled : Reply::no;
  _reply({.reply = choice == 0 ? Reply::yes : other, .password = {}});
}

void Entry::cancel()
{
  if (is_busy()) {
    return;
  }
  _answer = {};
  _first.clear();
  _turn(State::closed);
  Q_EMIT answered();
  Q_EMIT closeRequested();
}

void Entry::_submit_new(const QString& password)
{
  if (_state != State::again && !password.isEmpty()) {
    _first = password;
    _turn(State::again);
    Q_EMIT cleared();
  }
  else if (_state != State::again || password == _first) {
    _reply({.reply = Reply::yes, .password = password.toUtf8()});
  }
  else {
    _first.clear();
    _refuse(State::differs);
  }
}

void Entry::_reply(const Answer& answer)
{
  _answer = answer;
  _first.clear();
  _turn(State::answered);
  Q_EMIT answered();
}

void Entry::_refuse(State state)
{
  _turn(state);
  Q_EMIT refused();
}

void Entry::_turn(State state)
{
  _state = state;
  Q_EMIT viewChanged();
}

}
