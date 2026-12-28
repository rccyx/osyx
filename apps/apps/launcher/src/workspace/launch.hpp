#ifndef LAUNCHER_WORKSPACE_LAUNCH_HPP
#define LAUNCHER_WORKSPACE_LAUNCH_HPP

#include <QString>
#include <QStringList>
#include <ryx/result.hpp>

namespace launcher {

[[nodiscard]] ryx::Result<void, QString> launch(const QStringList& command);

}

#endif
