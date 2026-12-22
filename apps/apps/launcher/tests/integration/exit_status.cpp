#include "harness/check.hpp"
#include "integration/launcher.hpp"

#include <QByteArray>
#include <QCoreApplication>
#include <QProcess>
#include <QStringList>
#include <sysexits.h>

namespace {
struct Exit
{
  int status;
  QByteArray message;
};

Exit _run(const Home& home, const QStringList& arguments = {})
{
  QProcess launcher;
  home.start(launcher, arguments);
  check(launcher.waitForFinished(5000));
  check(launcher.exitStatus() == QProcess::NormalExit);
  return {.status = launcher.exitCode(),
          .message = launcher.readAllStandardError()};
}

void unexpected_argument_is_a_usage_error()
{
  const Home home;
  const auto exit = _run(home, {"unexpected"});
  check(exit.status == EX_USAGE && exit.message.contains("usage: launcher"));
}

void missing_catalog_is_an_io_error()
{
  const Home home;
  const auto exit = _run(home);
  check(exit.status == EX_IOERR && exit.message.contains("config.toml"));
}

void invalid_catalog_is_a_config_error()
{
  const Home home;
  home.write_settings("config.toml", "apps = 5\n");
  const auto exit = _run(home);
  check(exit.status == EX_CONFIG && exit.message.contains("config.toml"));
}

void missing_theme_is_an_io_error()
{
  const Home home;
  home.write_settings("config.toml", "apps = []\n");
  const auto exit = _run(home);
  check(exit.status == EX_IOERR && exit.message.contains("theme.toml"));
}

void invalid_theme_is_a_config_error()
{
  const Home home;
  home.write_settings("config.toml", "apps = []\n");
  home.write_settings("theme.toml", "[theme]\naccent='#22aa33'\n");
  const auto exit = _run(home);
  check(exit.status == EX_CONFIG && exit.message.contains("theme.toml"));
}
}

int main(int argc, char** argv)
{
  const QCoreApplication app(argc, argv);
  unexpected_argument_is_a_usage_error();
  missing_catalog_is_an_io_error();
  invalid_catalog_is_a_config_error();
  missing_theme_is_an_io_error();
  invalid_theme_is_a_config_error();
}
