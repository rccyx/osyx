#include "process.hpp"

#include "config/config.hpp"

#include <QProcess>
#include <optional>
#include <ryx/result.hpp>

namespace launcher {

ryx::Result<void, LaunchError> launch(const App& app)
{
  if (app.command.isEmpty() || app.command.front().trimmed().isEmpty()) {
    return ryx::err(LaunchError{.message = app.name + ": empty command",
                                .cause = std::nullopt});
  }
  QProcess child;
  child.setProgram(app.command.front());
  child.setArguments(app.command.mid(1));
  child.setStandardInputFile(QProcess::nullDevice());
  child.setStandardOutputFile(QProcess::nullDevice());
  child.setStandardErrorFile(QProcess::nullDevice());
  if (!child.startDetached()) {
    return ryx::err(LaunchError{.message = app.name + ": " + child.errorString(),
                                .cause = child.error()});
  }
  return ryx::ok();
}

}
