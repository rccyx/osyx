#include "network/network.hpp"

#include "network/manager.hpp"
#include "network/nmcli.hpp"
#include "network/table.hpp"
#include "process/process.hpp"

#include <QDBusConnection>
#include <QDBusError>
#include <QDBusInterface>
#include <QDBusReply>
#include <QString>
#include <QStringList>
#include <expected>
#include <ryx/ryx.hpp>
#include <utility>

namespace osyx::network {

namespace {

constexpr QLatin1StringView PATIENCE_SECONDS{"30"};
constexpr int NO_SUCH_PROFILE = 10;

QString _argument(Rescan rescan)
{
  switch (rescan) {
    case Rescan::automatic:
      return "auto";
    case Rescan::never:
      return "no";
    case Rescan::always:
      return "yes";
  }
  std::unreachable();
}

Done _finished(const std::expected<QString, process::ExitError>& ran)
{
  return ran.transform([](const QString&) {});
}

ryx::task<Done> _change(QStringList arguments)
{
  co_return _finished(co_await nmcli(std::move(arguments)));
}

}

std::expected<bool, QDBusError> online()
{
  QDBusInterface manager(SERVICE, PATH, SERVICE, QDBusConnection::systemBus());
  const QDBusReply<uint> state = manager.call("CheckConnectivity");
  if (!state.isValid()) {
    return std::unexpected(state.error());
  }
  return state.value() == FULL_CONNECTIVITY;
}

ryx::task<Networks> scan(Rescan rescan)
{
  const auto listed =
      co_await nmcli({"-t", "-e", "yes", "-f", "IN-USE,SSID,SIGNAL,SECURITY",
                      "device", "wifi", "list", "--rescan", _argument(rescan)});
  co_return listed.transform(parse_networks);
}

ryx::task<Done> forget(QString ssid)
{
  const auto ran = co_await nmcli({"connection", "delete", "id", ssid});
  if (!ran && ran.error().code == NO_SUCH_PROFILE) {
    co_return Done{};
  }
  co_return _finished(ran);
}

ryx::task<Done> remember(const Login& login)
{
  QStringList profile{"connection", "add",      "type", "wifi",
                      "con-name",   login.ssid, "ssid", login.ssid};
  if (login.security != Security::open) {
    const bool wpa3 = login.security == Security::personal_wpa3;
    profile << "wifi-sec.key-mgmt" << (wpa3 ? "sae" : "wpa-psk") << "wifi-sec.psk"
            << login.password;
  }
  return _change(std::move(profile));
}

ryx::task<Done> connect_to(const QString& ssid)
{
  return _change({"-w", PATIENCE_SECONDS, "connection", "up", "id", ssid});
}

}
