#include "action/execute.hpp"

#include <QByteArray>
#include <QByteArrayList>
#include <QFile>
#include <QStandardPaths>
#include <QString>
#include <QStringList>
#include <ryx/result.hpp>
#include <unistd.h>
#include <vector>

namespace power {

ryx::Result<void, QString> execute(const QStringList& command)
{
  const auto program = QStandardPaths::findExecutable(command.front());
  if (program.isEmpty()) {
    return ryx::err(command.front() + ": command not found");
  }
  QByteArrayList words;
  for (const auto& word : command) {
    words.push_back(QFile::encodeName(word));
  }
  std::vector<char*> arguments;
  for (auto& word : words) {
    arguments.push_back(word.data());
  }
  arguments.push_back(nullptr);
  execv(QFile::encodeName(program).constData(), arguments.data());
  return ryx::err(program + ": " + qt_error_string());
}

}
