#include "network/network.hpp"

#include "network/nmcli.hpp"
#include "network/table.hpp"
#include "process/process.hpp"

#include <QLatin1StringView>
#include <QList>
#include <QString>
#include <ryx/ryx.hpp>
#include <utility>

namespace osyx::network {

namespace {

constexpr int NO_SUCH_PROFILE = 10;

QLatin1StringView _flag(Rescan rescan)
{
  switch (rescan) {
    case Rescan::automatic:
      return QLatin1StringView{"auto"};
    case Rescan::never:
      return QLatin1StringView{"no"};
    case Rescan::always:
      return QLatin1StringView{"yes"};
  }
  std::unreachable();
}

}

ryx::task<ryx::Result<QList<Network>, process::ExitError>>
list_networks(Rescan rescan)
{
  const auto listed = co_await nmcli::query(
      {"-t", "-e", "yes", "-f", "IN-USE,SSID,SIGNAL,SECURITY", "device", "wifi",
       "list", "--rescan", _flag(rescan)});
  co_return listed.transform(parse_networks);
}

ryx::task<ryx::Result<void, process::ExitError>> delete_profile(QString ssid)
{
  auto deleted = co_await nmcli::change({"connection", "delete", "id", ssid});
  if (!deleted && deleted.error().code == NO_SUCH_PROFILE) {
    co_return ryx::ok();
  }
  co_return deleted;
}

}
