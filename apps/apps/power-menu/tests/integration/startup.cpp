#include "harness/check.hpp"
#include "integration/home.hpp"

#include <QCoreApplication>
#include <QFile>
#include <QProcess>
#include <QStringList>
#include <QTest>
#include <sysexits.h>

namespace {
void second_menu_exits_and_leaves_the_first_open()
{
  const Home home;
  QProcess first;
  home.start(first);
  check(QTest::qWaitFor(
      [&home] { return QFile::exists(home.jobs().filePath("menu.lock")); }));
  QProcess second;
  home.start(second);
  finish(second);
  check(second.exitCode() == EX_OK);
  check(first.state() == QProcess::Running);
  first.kill();
  check(first.waitForFinished());
}

void wrong_arguments_print_the_usage()
{
  const Home home;
  for (const auto& arguments :
       {
           QStringList{"reboot"},
           QStringList{"task", "--"},
           QStringList{"--fire"}
  })
  {
    QProcess process;
    home.start(process, arguments);
    finish(process);
    check(process.exitCode() == EX_USAGE);
  }
}

void unknown_timer_does_nothing()
{
  const Home home;
  QProcess process;
  home.start(process, {"--fire", "nothing"});
  finish(process);
  check(process.exitCode() == EX_OK);
  check(!QFile::exists(home.marker()));
}
}

int main(int argc, char** argv)
{
  const QCoreApplication app(argc, argv);
  second_menu_exits_and_leaves_the_first_open();
  wrong_arguments_print_the_usage();
  unknown_timer_does_nothing();
}
