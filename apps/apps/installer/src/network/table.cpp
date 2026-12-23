#include "network/table.hpp"

#include "network/network.hpp"

#include <QList>
#include <QString>
#include <QStringList>
#include <algorithm>
#include <functional>

namespace osyx::network {

namespace {

constexpr qsizetype COLUMNS = 4;

Security _security(const QString& reported)
{
  if (reported.isEmpty() || reported == "--") {
    return Security::open;
  }
  if (reported.contains("802.1X") || reported.contains("WEP") ||
      reported.contains("OWE"))
  {
    return Security::unsupported;
  }
  if (reported.contains("WPA1") || reported.contains("WPA2")) {
    return Security::personal;
  }
  return reported.contains("WPA3") ? Security::personal_wpa3
                                   : Security::unsupported;
}

QStringList _columns(const QString& line)
{
  QStringList columns{QString()};
  bool escaped = false;
  for (const QChar letter : line) {
    if (!escaped && letter == '\\') {
      escaped = true;
      continue;
    }
    if (!escaped && letter == ':') {
      columns.append(QString());
      continue;
    }
    columns.last().append(letter);
    escaped = false;
  }
  return columns;
}

}

QList<Network> parse_networks(const QString& output)
{
  QList<Network> networks;
  for (const QString& line : output.split('\n', Qt::SkipEmptyParts)) {
    const QStringList columns = _columns(line);
    if (columns.size() < COLUMNS || columns.at(1).isEmpty() ||
        std::ranges::contains(networks, columns.at(1), &Network::ssid))
    {
      continue;
    }
    networks.append({.ssid = columns.at(1),
                     .signal = columns.at(2).toInt(),
                     .security = _security(columns.at(3)),
                     .active = columns.at(0) == "*"});
  }
  std::ranges::stable_sort(networks, std::ranges::greater{}, &Network::signal);
  return networks;
}

}
