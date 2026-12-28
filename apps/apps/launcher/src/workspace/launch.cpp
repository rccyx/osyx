#include "workspace/launch.hpp"

#include <QProcess>
#include <QString>
#include <QStringList>
#include <ryx/result.hpp>

namespace launcher {

ryx::Result<void, QString> launch(const QStringList& command)
{
  QProcess child;
  child.setProgram(command.value(0));
  child.setArguments(command.mid(1));
  child.setStandardInputFile(QProcess::nullDevice());
  child.setStandardOutputFile(QProcess::nullDevice());
  child.setStandardErrorFile(QProcess::nullDevice());
  if (!child.startDetached()) {
    return ryx::err(child.errorString());
  }
  return ryx::ok();
}

}
