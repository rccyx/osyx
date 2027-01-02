#include "harness/check.hpp"

#include <QByteArray>
#include <QCoreApplication>
#include <QDir>
#include <QFile>
#include <QFileDevice>
#include <QIODevice>
#include <QProcess>
#include <QString>
#include <QStringList>
#include <QTemporaryDir>
#include <sysexits.h>

namespace {
struct Exit
{
  int status;
  QByteArray message;
};

void _prepare(const QTemporaryDir& home)
{
  const QDir folder(home.path());
  check(folder.mkpath("runtime") && folder.mkpath(".config/osyx/notifications"));
  check(QFile::setPermissions(folder.filePath("runtime"),
                              QFileDevice::ReadOwner | QFileDevice::WriteOwner |
                                  QFileDevice::ExeOwner));
}

Exit _run(const QTemporaryDir& home, const QStringList& arguments = {})
{
  auto environment = QProcessEnvironment::systemEnvironment();
  environment.insert("HOME", home.path());
  environment.insert("XDG_RUNTIME_DIR", home.filePath("runtime"));
  QProcess window;
  window.setProcessEnvironment(environment);
  window.start(QStringLiteral(NOTIFICATIONS_EXECUTABLE), arguments);
  check(window.waitForFinished(5000));
  check(window.exitStatus() == QProcess::NormalExit);
  return {.status = window.exitCode(), .message = window.readAllStandardError()};
}

void unexpected_argument_is_a_usage_error()
{
  const QTemporaryDir home;
  _prepare(home);
  const auto exit = _run(home, {"unexpected"});
  check(exit.status == EX_USAGE && exit.message.contains("usage: notifications"));
}

void missing_theme_is_an_io_error()
{
  const QTemporaryDir home;
  _prepare(home);
  const auto exit = _run(home);
  check(exit.status == EX_IOERR && exit.message.contains("theme.toml"));
}

void invalid_theme_is_a_config_error()
{
  const QTemporaryDir home;
  _prepare(home);
  QFile theme(home.filePath(".config/osyx/notifications/theme.toml"));
  check(theme.open(QIODevice::WriteOnly) && theme.write("[theme]\n") > 0);
  theme.close();
  const auto exit = _run(home);
  check(exit.status == EX_CONFIG && exit.message.contains("theme.toml"));
}

void starting_it_without_herald_is_a_usage_error()
{
  const QTemporaryDir home;
  _prepare(home);
  check(QFile::copy(QStringLiteral(NOTIFICATIONS_SOURCE_DIR "/config/theme.toml"),
                    home.filePath(".config/osyx/notifications/theme.toml")));
  const auto exit = _run(home);
  check(exit.status == EX_USAGE && exit.message.contains("herald"));
}
}

int main(int argc, char** argv)
{
  const QCoreApplication app(argc, argv);
  unexpected_argument_is_a_usage_error();
  missing_theme_is_an_io_error();
  invalid_theme_is_a_config_error();
  starting_it_without_herald_is_a_usage_error();
}
