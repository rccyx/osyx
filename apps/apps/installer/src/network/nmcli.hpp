#ifndef OSYX_NMCLI_HPP
#define OSYX_NMCLI_HPP

#include "process/process.hpp"

#include <QString>
#include <QStringList>
#include <ryx/ryx.hpp>

namespace osyx::network::nmcli {

[[nodiscard]] ryx::task<ryx::Result<QString, process::ExitError>>
query(QStringList arguments);

[[nodiscard]] ryx::task<ryx::Result<void, process::ExitError>>
change(QStringList arguments);

}

#endif
