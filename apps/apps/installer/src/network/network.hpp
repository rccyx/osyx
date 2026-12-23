#ifndef OSYX_NETWORK_HPP
#define OSYX_NETWORK_HPP

#include "network/monitor.hpp" // IWYU pragma: export
#include "process/process.hpp"

#include <QDBusError>
#include <QList>
#include <QString>
#include <cstdint>
#include <expected>
#include <ryx/ryx.hpp>
#include <utility>

namespace osyx::network {

enum class Security : std::uint8_t
{
  open,
  personal,
  personal_wpa3,
  unsupported,
};

enum class Rescan : std::uint8_t
{
  automatic,
  never,
  always,
};

struct Network
{
  QString ssid;
  int signal = 0;
  Security security = Security::open;
  bool active = false;

  friend bool operator==(const Network&, const Network&) = default;
};

struct Login
{
  QString ssid;
  Security security = Security::open;
  QString password;
};

using Networks = std::expected<QList<Network>, process::ExitError>;
using Done = std::expected<void, process::ExitError>;

[[nodiscard]] std::expected<bool, QDBusError> online();
[[nodiscard]] ryx::task<Networks> scan(Rescan rescan);
[[nodiscard]] ryx::task<Done> forget(QString ssid);
[[nodiscard]] ryx::task<Done> remember(const Login& login);
[[nodiscard]] ryx::task<Done> connect_to(const QString& ssid);

[[nodiscard]] inline auto join(Login login)
{
  return ryx::run<"OldProfileKept">([ssid = login.ssid] { return forget(ssid); })
      .next<"ProfileNotSaved">([login] { return remember(login); })
      .next<"NotConnected">(
          [ssid = std::move(login.ssid)] { return connect_to(ssid); });
}

}

#endif
