#include "harness/check.hpp"

#include <QByteArray>
#include <QCoreApplication>
#include <QProcess>
#include <QProcessEnvironment>
#include <QString>
#include <QTemporaryDir>

namespace {
void without_hyprland_the_terminal_asks()
{
  const QTemporaryDir runtime;
  auto environment = QProcessEnvironment::systemEnvironment();
  environment.insert("XDG_RUNTIME_DIR", runtime.path());
  QProcess box;
  box.setProcessEnvironment(environment);
  box.start(QStringLiteral(WARDEN_GPG_EXECUTABLE), {"--display", ":0"});
  box.write("GETINFO flavor\nBYE\n");
  check(box.waitForFinished(5000) && box.exitCode() == 0);
  check(box.readAllStandardOutput().contains("D curses"));
}
}

int main(int argc, char** argv)
{
  const QCoreApplication app(argc, argv);
  without_hyprland_the_terminal_asks();
}
