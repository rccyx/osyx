#include "polkit/session.hpp"

#include "prompt/attempt.hpp"
#include "prompt/request.hpp"

#include <QString>
#include <Qt>
#include <QtCore/qtmetamacros.h>
#include <memory>
#include <polkitqt1-agent-session.h>
#include <polkitqt1-identity.h>

namespace warden::polkit {

using PolkitSession = PolkitQt1::Agent::Session;

Session::Session(const Request& request, const QString& password)
    : _password(password)
    , _session(std::make_unique<PolkitSession>(
          PolkitQt1::UnixUserIdentity(request.user), request.cookie))
{
  const auto* session = _session.get();
  connect(session, &PolkitSession::request, this, &Session::_answer,
          Qt::QueuedConnection);
  connect(session, &PolkitSession::showInfo, this, &Session::_hear,
          Qt::QueuedConnection);
  connect(session, &PolkitSession::showError, this, &Session::_hear_error,
          Qt::QueuedConnection);
  connect(session, &PolkitSession::completed, this, &Attempt::ended,
          Qt::QueuedConnection);
  _session->initiate();
}

void Session::cancel()
{
  _password.reset();
  _session.reset();
}

void Session::_answer()
{
  if (!_session) {
    return;
  }
  if (!_password) {
    cancel();
    Q_EMIT ended(false);
    return;
  }
  _session->setResponse(*_password);
  _password.reset();
}

void Session::_hear(const QString& text)
{
  if (text == PASSWORD_REFUSED) {
    _at_reader = true;
    Q_EMIT passwordRefused();
  }
  else if (_at_reader) {
    Q_EMIT fingerReady();
  }
}

void Session::_hear_error()
{
  if (_at_reader) {
    Q_EMIT fingerMissed();
  }
}

}
