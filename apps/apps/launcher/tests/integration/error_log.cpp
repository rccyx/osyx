#include "harness/check.hpp"
#include "integration/launcher.hpp"

#include <QCoreApplication>
#include <QFile>
#include <QIODevice>
#include <QProcess>

namespace {
void errors_are_printed_and_kept()
{
  const Home home;
  for (int opened = 1; opened <= 2; ++opened) {
    QProcess launcher;
    home.start(launcher);
    check(launcher.waitForFinished(5000));
    check(launcher.readAllStandardError().contains("can't read the app list"));
    QFile log(home.error_log());
    check(log.open(QIODevice::ReadOnly));
    check(log.readAll().count("can't read the app list") == opened);
  }
}

void nothing_is_written_without_errors()
{
  const Home home;
  home.write_settings("config.toml", "apps = []\n");
  home.use_shipped_theme();
  QProcess launcher;
  home.start(launcher);
  check(!launcher.waitForFinished(1000));
  launcher.kill();
  check(launcher.waitForFinished());
  check(!QFile::exists(home.error_log()));
}
}

int main(int argc, char** argv)
{
  const QCoreApplication app(argc, argv);
  errors_are_printed_and_kept();
  nothing_is_written_without_errors();
}
