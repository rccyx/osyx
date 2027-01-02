#include "harness/check.hpp"
#include "harness/fake_nmcli.hpp"
#include "harness/finish.hpp"
#include "network/network.hpp"
#include "process/process.hpp"
#include "work.hpp"

#include <QCoreApplication>
#include <QDeadlineTimer>
#include <QEventLoop>
#include <QStringList>
#include <csignal>
#include <optional>
#include <ryx/ryx.hpp>
#include <string>
#include <sys/types.h>
#include <utility>

using osyx::network::Login;
using osyx::network::Security;
using osyx::process::ExitError;

namespace {

ryx::task<std::string> join(Login login)
{
  const auto tag = [](const auto& failure) {
    return std::string(failure.tag());
  };
  co_return co_await osyx::network::join(std::move(login))
      .match([] { return std::string("joined"); }, ryx::on<"OldProfileKept">(tag),
             ryx::on<"ProfileNotSaved">(tag), ryx::on<"NotConnected">(tag));
}

void a_protected_network_is_saved_with_its_password_then_connected()
{
  const FakeNmcli nmcli("exit 0");
  check_equal(finish(join({.ssid = "Home",
                           .security = Security::personal,
                           .password = "correct horse"})),
              "joined");
  check((nmcli.calls() ==
         QStringList{"connection delete id Home",
                     "connection add type wifi con-name Home ssid Home "
                     "wifi-sec.key-mgmt wpa-psk wifi-sec.psk correct horse",
                     "-w 30 connection up id Home"}));
}

void wpa3_uses_its_own_key_type()
{
  const FakeNmcli nmcli("exit 0");
  check_equal(finish(join({.ssid = "Home",
                           .security = Security::personal_wpa3,
                           .password = "secret"})),
              "joined");
  check(nmcli.calls().at(1).contains("wifi-sec.key-mgmt sae"));
}

void an_open_network_is_saved_without_a_password()
{
  const FakeNmcli nmcli("exit 0");
  check_equal(
      finish(join({.ssid = "Cafe", .security = Security::open, .password = {}})),
      "joined");
  check(nmcli.calls().at(1) == "connection add type wifi con-name Cafe ssid Cafe");
}

void a_network_never_saved_before_can_be_joined()
{
  const FakeNmcli nmcli("[ \"$2\" = delete ] && exit 10\nexit 0");
  check_equal(
      finish(join({.ssid = "New", .security = Security::open, .password = {}})),
      "joined");
}

void a_profile_that_was_not_saved_is_never_connected()
{
  const FakeNmcli nmcli("[ \"$2\" = add ] && exit 2\nexit 0");
  check_equal(
      finish(join({.ssid = "Home", .security = Security::open, .password = {}})),
      "ProfileNotSaved");
  check(nmcli.calls().size() == 2);
}

void a_refused_connection_is_reported()
{
  const FakeNmcli nmcli("[ \"$1\" = -w ] && exit 4\nexit 0");
  check_equal(
      finish(join({.ssid = "Home", .security = Security::open, .password = {}})),
      "NotConnected");
}

void a_failed_scan_keeps_what_nmcli_said()
{
  const FakeNmcli nmcli("echo 'Wi-Fi is disabled' >&2\nexit 1");
  const auto error =
      finish(osyx::network::scan(osyx::network::Rescan::automatic)
                 .match([](const auto&) { return std::optional<ExitError>{}; },
                        ryx::on<"WifiListFailed">([](const auto& failure) {
                          return std::optional<ExitError>{failure.cause};
                        })));
  check(error && error->code == 1 && error->reason == "Wi-Fi is disabled");
}

template <class Condition> void wait_for(Condition condition)
{
  const QDeadlineTimer deadline(10'000);
  while (!condition() && !deadline.hasExpired()) {
    QCoreApplication::processEvents(QEventLoop::AllEvents, 20);
  }
  check(condition());
}

void dropping_a_join_stops_nmcli_and_goes_no_further()
{
  const FakeNmcli nmcli("echo $$ >\"${0%/*}/pid\"\nexec sleep 30");
  std::optional<std::string> result;
  osyx::Work work = osyx::Work::start(
      keep(join({.ssid = "Home", .security = Security::open, .password = {}}),
           &result));
  wait_for([&nmcli] { return !nmcli.read("pid").isEmpty(); });
  const pid_t pid = nmcli.read("pid").front().toInt();
  work = osyx::Work();
  wait_for([pid] { return kill(pid, 0) != 0; });
  check(!result);
  check(nmcli.calls().size() == 1);
}

}

int main(int argc, char** argv)
{
  const QCoreApplication app(argc, argv);
  a_protected_network_is_saved_with_its_password_then_connected();
  wpa3_uses_its_own_key_type();
  an_open_network_is_saved_without_a_password();
  a_network_never_saved_before_can_be_joined();
  a_profile_that_was_not_saved_is_never_connected();
  a_refused_connection_is_reported();
  a_failed_scan_keeps_what_nmcli_said();
  dropping_a_join_stops_nmcli_and_goes_no_further();
}
