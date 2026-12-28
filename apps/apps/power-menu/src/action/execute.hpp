#ifndef POWER_ACTION_EXECUTE_HPP
#define POWER_ACTION_EXECUTE_HPP

#include <QString>
#include <QStringList>
#include <ryx/result.hpp>

namespace power {

[[nodiscard]] ryx::Result<void, QString> execute(const QStringList& command);

}

#endif
