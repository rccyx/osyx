#ifndef WARDEN_POLKIT_AGENT_HPP
#define WARDEN_POLKIT_AGENT_HPP

#include "prompt/request.hpp"

#include <QString>
#include <map>
#include <memory>
#include <polkitqt1-agent-listener.h>
#include <polkitqt1-agent-session.h>
#include <polkitqt1-details.h>
#include <polkitqt1-identity.h>

namespace warden::polkit {

class Agent final : public PolkitQt1::Agent::Listener
{
  Q_OBJECT
private:
  std::map<QString, std::unique_ptr<PolkitQt1::Agent::AsyncResult>> _pending;

public:
  void finish(const QString& cookie);

  void initiateAuthentication(const QString& action, const QString& message,
                              const QString& icon,
                              const PolkitQt1::Details& details,
                              const QString& cookie,
                              const PolkitQt1::Identity::List& identities,
                              PolkitQt1::Agent::AsyncResult* reply) override;
  bool initiateAuthenticationFinish() override;
  void cancelAuthentication() override;

Q_SIGNALS:
  void requested(const warden::Request& request);
  void cancelled();
};

}

#endif
