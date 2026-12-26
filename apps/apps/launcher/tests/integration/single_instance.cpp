#include "harness/check.hpp"
#include "integration/launcher.hpp"

#include <QCoreApplication>
#include <QElapsedTimer>
#include <QFile>
#include <QProcess>
#include <QThread>
#include <sysexits.h>

namespace {
void _wait_until_open(const Home& home, QProcess& launcher)
{
  QElapsedTimer timer;
  timer.start();
  while (!QFile::exists(home.lock()) && timer.elapsed() < 5000) {
    QThread::msleep(10);
  }
  check(QFile::exists(home.lock()));
  check(!launcher.waitForFinished(100));
}

void _close(QProcess& launcher)
{
  launcher.kill();
  check(launcher.waitForFinished());
}

void second_launcher_exits_and_leaves_the_first_open()
{
  const Home home;
  home.write_settings("config.toml", "apps = []\n");
  home.use_shipped_theme();
  QProcess first;
  home.start(first);
  _wait_until_open(home, first);

  QProcess second;
  home.start(second);
  check(second.waitForFinished(5000));
  check(second.exitCode() == EX_OK);
  check(first.state() == QProcess::Running);
  _close(first);
}

void launcher_opens_again_after_a_crash()
{
  const Home home;
  home.write_settings("config.toml", "apps = []\n");
  home.use_shipped_theme();
  QProcess crashed;
  home.start(crashed);
  _wait_until_open(home, crashed);
  _close(crashed);
  check(QFile::exists(home.lock()));

  QProcess next;
  home.start(next);
  _wait_until_open(home, next);
  _close(next);
}
}

int main(int argc, char** argv)
{
  const QCoreApplication app(argc, argv);
  second_launcher_exits_and_leaves_the_first_open();
  launcher_opens_again_after_a_crash();
}
