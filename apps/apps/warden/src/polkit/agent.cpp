#include "polkit/agent.hpp"

#include "caller.hpp"
#include "printable.hpp"
#include "prompt/request.hpp"

#include <QDebug>
#include <QString>
#include <QtCore/qtmetamacros.h>
#include <QtLogging>
#include <QtTypes>
#include <algorithm>
#include <memory>
#include <polkitqt1-agent-session.h>
#include <polkitqt1-details.h>
#include <polkitqt1-identity.h>
#include <pwd.h>
#include <sys/types.h>
#include <unistd.h>
#include <vector>

namespace warden::polkit {
namespace {

std::vector<uid_t> _users(const PolkitQt1::Identity::List& identities)
{
  std::vector<uid_t> users;
  for (auto identity : identities) {
    if (identity.toString().startsWith("unix-user:")) {
      users.push_back(identity.toUnixUserIdentity().uid());
    }
  }
  return users;
}

QString _account(uid_t user)
{
  const auto* entry = user == getuid() ? nullptr : getpwuid(user);
  return entry == nullptr ? QString{} : QString::fromLocal8Bit(entry->pw_name);
}

struct About
{
  QString program;
  QString reason;
};

About _about(const QString& action, const QString& message)
{
  const auto split = action == "org.osyx.warden.sudo" ? message.indexOf('|') : -1;
  return {.program = message.left(std::max<qsizetype>(split, 0)),
          .reason = message.mid(split + 1)};
}

QString _asker(const PolkitQt1::Details& details)
{
  const auto caller = details.lookup("polkit.caller-pid");
  return process_name(caller) == "pkexec" ? caller
                                          : details.lookup("polkit.subject-pid");
}

}

void Agent::finish(const QString& cookie)
{
  const auto reply = _pending.extract(cookie);
  if (!reply.empty()) {
    reply.mapped()->setCompleted();
  }
}

// NOLINTNEXTLINE(readability-function-size)
void Agent::initiateAuthentication(const QString& action, const QString& message,
                                   [[maybe_unused]] const QString& icon,
                                   const PolkitQt1::Details& details,
                                   const QString& cookie,
                                   const PolkitQt1::Identity::List& identities,
                                   PolkitQt1::Agent::AsyncResult* reply)
{
  _pending[cookie].reset(reply);
  const auto users = _users(identities);
  if (users.empty()) {
    qWarning() << "warden: refused, no user can approve" << action;
    finish(cookie);
    return;
  }
  const bool mine = std::ranges::contains(users, getuid());
  const auto user = mine ? getuid() : users.front();
  const auto about = _about(action, message.isEmpty() ? action : message);
  Q_EMIT requested({.cookie = cookie,
                    .pid = details.lookup("polkit.subject-pid"),
                    .user = user,
                    .account = _account(user),
                    .app = printable(asking_app(_asker(details), about.program)),
                    .reason = printable(about.reason.simplified())});
}

bool Agent::initiateAuthenticationFinish()
{
  return true;
}

void Agent::cancelAuthentication()
{
  Q_EMIT cancelled();
}

}
