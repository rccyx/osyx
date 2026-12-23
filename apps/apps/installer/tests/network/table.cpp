#include "network/table.hpp"

#include "harness/check.hpp"
#include "network/network.hpp"

#include <QString>

using osyx::network::parse_networks;
using osyx::network::Security;

namespace {

Security security(const QString& reported)
{
  const auto networks = parse_networks(" :Home:50:" + reported);
  check(networks.size() == 1);
  return networks.front().security;
}

void a_colon_or_backslash_in_a_name_is_kept()
{
  const auto networks = parse_networks(R"( :Cafe\: up\\down:50:WPA2)");
  check(networks.size() == 1 && networks.front().ssid == R"(Cafe: up\down)");
}

void the_strongest_network_comes_first()
{
  const auto networks = parse_networks(" :Weak:20:WPA2\n*:Strong:90:WPA2\n");
  check(networks.size() == 2);
  check(networks.front().ssid == "Strong" && networks.front().active);
  check(networks.back().signal == 20 && !networks.back().active);
}

void a_name_seen_twice_is_listed_once()
{
  const auto networks = parse_networks("*:Home:40:WPA2\n :Home:80:WPA2\n");
  check(networks.size() == 1 && networks.front().active);
}

void hidden_networks_and_broken_lines_are_skipped()
{
  check(parse_networks(" ::70:WPA2\nnonsense\n").isEmpty());
}

void security_decides_how_to_sign_in()
{
  check(security("") == Security::open);
  check(security("--") == Security::open);
  check(security("WPA1 WPA2") == Security::personal);
  check(security("WPA2 WPA3") == Security::personal);
  check(security("WPA3") == Security::personal_wpa3);
  check(security("WPA2 802.1X") == Security::unsupported);
  check(security("WEP") == Security::unsupported);
  check(security("OWE") == Security::unsupported);
}

}

int main()
{
  a_colon_or_backslash_in_a_name_is_kept();
  the_strongest_network_comes_first();
  a_name_seen_twice_is_listed_once();
  hidden_networks_and_broken_lines_are_skipped();
  security_decides_how_to_sign_in();
}
