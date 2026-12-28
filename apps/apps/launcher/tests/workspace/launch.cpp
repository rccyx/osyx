#include "workspace/launch.hpp"

#include "harness/check.hpp"

#include <QCoreApplication>
#include <QElapsedTimer>
#include <QFile>
#include <QTemporaryDir>
#include <QThread>

namespace {
void missing_program_reports_that_it_failed_to_start()
{
  const QTemporaryDir directory;
  const auto launched = launcher::launch({directory.filePath("does-not-exist")});
  check(!launched.has_value() && !launched.error().isEmpty());
}

void empty_command_is_an_error()
{
  check(!launcher::launch({}).has_value());
}

void arguments_reach_the_program_without_a_shell()
{
  const QTemporaryDir directory;
  const auto literal = directory.filePath("$(echo bad);two words");
  check(launcher::launch({"/usr/bin/touch", "--", literal}).has_value());
  QElapsedTimer timer;
  timer.start();
  while (!QFile::exists(literal) && timer.elapsed() < 3000) {
    QThread::msleep(5);
  }
  check(QFile::exists(literal));
}
}

int main(int argc, char** argv)
{
  const QCoreApplication app(argc, argv);
  missing_program_reports_that_it_failed_to_start();
  empty_command_is_an_error();
  arguments_reach_the_program_without_a_shell();
}
