#ifndef OSYX_NMCLI_HPP
#define OSYX_NMCLI_HPP

#include "process/process.hpp"

#include <QString>
#include <QStringList>
#include <expected>
#include <ryx/ryx.hpp>

namespace osyx::network {

[[nodiscard]] ryx::task<std::expected<QString, process::ExitError>>
nmcli(QStringList arguments);

}

#endif
