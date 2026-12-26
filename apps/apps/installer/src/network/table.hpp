#ifndef OSYX_TABLE_HPP
#define OSYX_TABLE_HPP

#include "network/network.hpp"

#include <QList>
#include <QString>

namespace osyx::network {

[[nodiscard]] QList<Network> parse_networks(const QString& output);

}

#endif
