#include "harness/check.hpp"

#include <QByteArray>
#include <QCoreApplication>
#include <QDir>
#include <QFile>
#include <QFileDevice>
#include <QIODevice>
#include <QLockFile>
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
  check(folder.mkpath("runtime") && folder.mkpath(".config/osyx/warden"));
  check(QFile::setPermissions(folder.filePath("runtime"),
                              QFileDevice::ReadOwner | QFileDevice::WriteOwner |
                                  QFileDevice::ExeOwner));
}

Exit _run(const QTemporaryDir& home, const QStringList& arguments = {})
{
  auto environment = QProcessEnvironment::systemEnvironment();
  environment.insert("HOME", home.path());
  environment.insert("XDG_RUNTIME_DIR", home.filePath("runtime"));
  QProcess warden;
  warden.setProcessEnvironment(environment);
  warden.start(QStringLiteral(WARDEN_EXECUTABLE), arguments);
  check(warden.waitForFinished(5000));
  check(warden.exitStatus() == QProcess::NormalExit);
  return {.status = warden.exitCode(), .message = warden.readAllStandardError()};
}

void unexpected_argument_is_a_usage_error()
{
  const QTemporaryDir home;
  _prepare(home);
  const auto exit = _run(home, {"unexpected"});
  check(exit.status == EX_USAGE && exit.message.contains("usage: warden"));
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
  QFile theme(home.filePath(".config/osyx/warden/theme.toml"));
  check(theme.open(QIODevice::WriteOnly) && theme.write("[theme]\n") > 0);
  theme.close();
  const auto exit = _run(home);
  check(exit.status == EX_CONFIG && exit.message.contains("theme.toml"));
}

void second_warden_leaves_the_first_alone()
{
  const QTemporaryDir home;
  _prepare(home);
  QLockFile first(home.filePath("runtime/warden.lock"));
  check(first.tryLock(0));
  check(_run(home).status == EX_OK);
}
}

int main(int argc, char** argv)
{
  const QCoreApplication app(argc, argv);
  unexpected_argument_is_a_usage_error();
  missing_theme_is_an_io_error();
  invalid_theme_is_a_config_error();
  second_warden_leaves_the_first_alone();
}
