#include "card/program.hpp"

#include <QFile>
#include <QIODevice>
#include <QList>
#include <QStandardPaths>
#include <QString>

namespace notifications {
namespace {

Program _read_entry(const QString& path)
{
  Program program;
  QFile entry(path);
  if (!entry.open(QIODevice::ReadOnly | QIODevice::Text)) {
    return program;
  }
  bool inside = false;
  while (!entry.atEnd()) {
    const auto line = QString::fromUtf8(entry.readLine()).trimmed();
    const auto value = line.section('=', 1).trimmed();
    if (line.startsWith('[')) {
      inside = line == "[Desktop Entry]";
    }
    else if (inside && line.startsWith("Name=")) {
      program.name = value;
    }
    else if (inside && line.startsWith("Categories=")) {
      program.terminal = value.split(';').contains("TerminalEmulator");
    }
  }
  return program;
}

}

QList<Program> installed_programs(const QString& app)
{
  QList<Program> programs;
  if (app.isEmpty() || app.contains('/')) {
    return programs;
  }
  const auto name = app.toLower().replace(' ', '-');
  const auto entries = QStandardPaths::locateAll(
      QStandardPaths::ApplicationsLocation, name + ".desktop");
  for (const auto& path : entries) {
    programs.append(_read_entry(path));
  }
  return programs;
}

}
