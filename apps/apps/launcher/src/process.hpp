#ifndef LAUNCHER_PROCESS_HPP
#define LAUNCHER_PROCESS_HPP

#include "config/config.hpp"

#include <QProcess>
#include <optional>
#include <ryx/result.hpp>

namespace launcher {

struct LaunchError
{
  QString message;
  std::optional<QProcess::ProcessError> cause;
};

[[nodiscard]] ryx::Result<void, LaunchError> launch(const App& app);

}

#endif
