#ifndef OSYX_NETWORK_HPP
#define OSYX_NETWORK_HPP

#include "network/manager.hpp"
#include "network/monitor.hpp" // IWYU pragma: export
#include "network/nmcli.hpp"
#include "network/table.hpp" // IWYU pragma: export
#include "process/process.hpp"

#include <QDBusConnection>
#include <QDBusError>
#include <QDBusInterface>
#include <QDBusReply>
#include <QLatin1StringView>
#include <QList>
#include <QString>
#include <QStringList>
#include <cstdint>
#include <ryx/ryx.hpp>
#include <utility>

namespace osyx::network {

enum class Rescan : std::uint8_t
{
  automatic,
  never,
  always,
};

struct Login
{
  QString ssid;
  Security security = Security::open;
  QString password;
};

[[nodiscard]] ryx::task<ryx::Result<QList<Network>, process::ExitError>>
list_networks(Rescan rescan);

[[nodiscard]] ryx::task<ryx::Result<void, process::ExitError>>
delete_profile(QString ssid);

[[nodiscard]] inline auto online()
{
  return ryx::run<"ConnectivityUnknown">([]() -> ryx::Result<bool, QDBusError> {
    QDBusInterface manager(SERVICE, PATH, SERVICE, QDBusConnection::systemBus());
    const QDBusReply<uint> state = manager.call("CheckConnectivity");
    if (!state.isValid()) {
      return ryx::err(state.error());
    }
    return ryx::ok(state.value() == FULL_CONNECTIVITY);
  });
}

[[nodiscard]] inline auto scan(Rescan rescan)
{
  return ryx::run<"WifiListFailed">([rescan] { return list_networks(rescan); })
      .msg<"Couldn't look for networks. Try again.">();
}

[[nodiscard]] inline auto forget(QString ssid)
{
  return ryx::run<"OldProfileKept">(
      [ssid = std::move(ssid)] { return delete_profile(ssid); });
}

[[nodiscard]] inline auto remember(Login login)
{
  return ryx::run<"ProfileNotSaved">([login = std::move(login)] {
    QStringList profile{"connection", "add",      "type", "wifi",
                        "con-name",   login.ssid, "ssid", login.ssid};
    if (login.security != Security::open) {
      const bool wpa3 = login.security == Security::personal_wpa3;
      profile << "wifi-sec.key-mgmt" << (wpa3 ? "sae" : "wpa-psk")
              << "wifi-sec.psk" << login.password;
    }
    return nmcli::change(std::move(profile));
  });
}

[[nodiscard]] inline auto connect_to(QString ssid)
{
  return ryx::run<"NotConnected">([ssid = std::move(ssid)] {
    constexpr QLatin1StringView patience_seconds{"30"};
    return nmcli::change({"-w", patience_seconds, "connection", "up", "id", ssid});
  });
}

[[nodiscard]] inline auto join(Login login)
{
  return forget(login.ssid)
      .next([login] { return remember(login); })
      .next([ssid = std::move(login.ssid)] { return connect_to(ssid); });
}

}

#endif
