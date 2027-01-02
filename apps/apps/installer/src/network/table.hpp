#ifndef OSYX_TABLE_HPP
#define OSYX_TABLE_HPP

#include <QList>
#include <QString>
#include <cstdint>

namespace osyx::network {

enum class Security : std::uint8_t
{
  open,
  personal,
  personal_wpa3,
  unsupported,
};

struct Network
{
  QString ssid;
  int signal = 0;
  Security security = Security::open;
  bool active = false;

  friend bool operator==(const Network&, const Network&) = default;
};

[[nodiscard]] QList<Network> parse_networks(const QString& output);

}

#endif
