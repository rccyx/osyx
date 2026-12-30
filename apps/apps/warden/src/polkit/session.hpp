#ifndef WARDEN_POLKIT_SESSION_HPP
#define WARDEN_POLKIT_SESSION_HPP

#include "prompt/attempt.hpp"
#include "prompt/request.hpp"

#include <QString>
#include <memory>
#include <optional>
#include <polkitqt1-agent-session.h>

namespace warden::polkit {

inline constexpr auto PASSWORD_REFUSED =
    "Password not accepted, trying the fingerprint reader";

class Session final : public Attempt
{
  Q_OBJECT
private:
  std::optional<QString> _password;
  std::unique_ptr<PolkitQt1::Agent::Session> _session;
  bool _at_reader{false};

public:
  Session(const Request& request, const QString& password);

  void cancel() override;

private:
  void _answer();
  void _hear(const QString& text);
  void _hear_error();
};

}

#endif
