#include "wifi.hpp"

#include "network/network.hpp"
#include "utils/Logger.h"
#include "work.hpp"

#include <QList>
#include <QString>
#include <QUtf8StringView>
#include <QVariantList>
#include <QVariantMap>
#include <algorithm>
#include <ryx/ryx.hpp>
#include <utility>

namespace osyx {

using network::Rescan;
using network::Security;

Wifi::Wifi(QObject* parent)
    : QObject(parent)
{
  connect(&_monitor, &network::Monitor::changed, this, &Wifi::online_changed);
}

bool Wifi::online() const
{
  return _monitor.online();
}

bool Wifi::scanning() const
{
  return _scanning;
}

bool Wifi::joining() const
{
  return _joining;
}

QVariantList Wifi::networks() const
{
  QVariantList list;
  for (const network::Network& network : _networks) {
    list << QVariantMap{
        {"ssid",   network.ssid                      },
        {"signal", network.signal                    },
        {"secure", network.security != Security::open},
        {"active", network.active                    },
    };
  }
  return list;
}

const QString& Wifi::error() const
{
  return _error;
}

bool Wifi::passed() const
{
  return _passed;
}

void Wifi::watch()
{
  const auto report = [](const auto& failure) {
    cWarning() << "wifi: NetworkManager doesn't answer:"
               << QUtf8StringView(failure.tag()) << failure.cause.message();
  };
  _monitor.subscribe().match([] {}, ryx::on<"ChangesUnheard">(report));
  _monitor.refresh().match([] {}, ryx::on<"ConnectivityUnread">(report));
  _list(Rescan::automatic);
}

void Wifi::pass()
{
  _passed = true;
  emit passed_changed();
}

void Wifi::scan()
{
  clear();
  _list(Rescan::always);
}

void Wifi::clear()
{
  _fail({});
}

void Wifi::join(const QString& ssid, const QString& password)
{
  if (_joining) {
    return;
  }
  clear();
  const auto found =
      std::ranges::find(std::as_const(_networks), ssid, &network::Network::ssid);
  if (found == _networks.cend()) {
    _fail(tr("%1 is out of range. Look again.").arg(ssid));
    return;
  }
  if (found->security == Security::unsupported) {
    _fail(tr("%1 needs a kind of sign-in OSyx can't do yet. Pick another "
             "network.")
              .arg(ssid));
    return;
  }
  _ssid = ssid;
  _set_joining(true);
  _join = Work::start(
      _connect({.ssid = ssid, .security = found->security, .password = password}));
}

void Wifi::cancel()
{
  if (!_joining) {
    return;
  }
  _join = Work();
  _join = Work::start(_abandon());
}

void Wifi::_list(Rescan rescan)
{
  if (_scanning) {
    _stale = true;
    return;
  }
  _scanning = true;
  emit scanning_changed();
  _scan = Work::start(_refresh(rescan));
}

ryx::task<void> Wifi::_load(Rescan rescan)
{
  co_await network::scan(rescan).match(
      [this](QList<network::Network>& found) {
        if (found != _networks) {
          _networks = std::move(found);
          emit networks_changed();
        }
      },
      ryx::on<"WifiListFailed">([this](const auto& failure) {
        cWarning() << "wifi: cannot list networks:" << failure.cause.reason;
        _fail(QString::fromUtf8(failure.msg()));
      }));
}

ryx::task<void> Wifi::_refresh(Rescan rescan)
{
  co_await _load(rescan);
  while (std::exchange(_stale, false)) {
    co_await _load(Rescan::never);
  }
  _scanning = false;
  emit scanning_changed();
}

ryx::task<void> Wifi::_connect(network::Login login)
{
  const auto report = [](const auto& failure) {
    cWarning() << "wifi:" << QUtf8StringView(failure.tag())
               << failure.cause.reason;
    return false;
  };
  const bool joined = co_await network::join(login).match(
      [] { return true; }, ryx::on<"OldProfileKept">(report),
      ryx::on<"ProfileNotSaved">(report), ryx::on<"NotConnected">(report));
  if (!joined) {
    co_await _forget();
    _fail(login.security == Security::open
              ? tr("Couldn't connect to %1.").arg(login.ssid)
              : tr("Couldn't connect to %1. Check the password and try again.")
                    .arg(login.ssid));
  }
  _set_joining(false);
  _list(Rescan::never);
}

ryx::task<void> Wifi::_abandon()
{
  co_await _forget();
  _set_joining(false);
  _list(Rescan::never);
}

ryx::task<void> Wifi::_forget()
{
  co_await network::forget(_ssid).match(
      [] {}, ryx::on<"OldProfileKept">([](const auto& failure) {
        cWarning() << "wifi: can't remove the saved network:"
                   << failure.cause.reason;
      }));
}

void Wifi::_set_joining(bool joining)
{
  _joining = joining;
  emit joining_changed();
}

void Wifi::_fail(const QString& error)
{
  if (error != _error) {
    _error = error;
    emit error_changed();
  }
}

}
