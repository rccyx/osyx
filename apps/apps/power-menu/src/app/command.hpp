#ifndef POWER_APP_COMMAND_HPP
#define POWER_APP_COMMAND_HPP

#include <QStringList>

namespace power {

[[nodiscard]] int run_command(const QStringList& arguments);

}

#endif
