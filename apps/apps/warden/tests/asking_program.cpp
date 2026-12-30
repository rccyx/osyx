#include "caller.hpp"
#include "harness/check.hpp"

#include <QByteArray>
#include <QCoreApplication>
#include <QFile>
#include <QFileInfo>
#include <QIODevice>
#include <QProcess>
#include <QString>
#include <QStringList>
#include <QTemporaryDir>

namespace {
using warden::asking_app;
using warden::process_name;

class Family final
{
private:
  QTemporaryDir _folder;
  QProcess _process;
  QByteArray _typed;

public:
  Family()
  {
    check(QFile::copy("/usr/bin/sleep", _folder.filePath("sudo")));
    check(QFile::copy("/usr/bin/sleep", _folder.filePath("systemctl")));
    check(QFile::copy("/usr/bin/tail", _folder.filePath("pkexec")));
  }
  ~Family()
  {
    _process.write("kill $!\n");
    _process.closeWriteChannel();
    _process.waitForFinished();
  }
  Family(const Family&) = delete;
  Family& operator=(const Family&) = delete;
  Family(Family&&) = delete;
  Family& operator=(Family&&) = delete;

  [[nodiscard]] QString path(const QString& name) const
  {
    return _folder.filePath(name);
  }
  [[nodiscard]] QString start(const QString& program, const QStringList& words)
  {
    _process.start(program, words);
    check(_process.waitForStarted());
    _process.write(_typed);
    return child();
  }
  void type(const QByteArray& line)
  {
    _typed = line;
  }
  [[nodiscard]] QString child()
  {
    check(_process.waitForReadyRead());
    return QString::fromUtf8(_process.readLine()).trimmed();
  }
  void script(const QString& name, const QByteArray& body) const
  {
    QFile file(path(name));
    check(file.open(QIODevice::WriteOnly) && file.write(body) == body.size());
    check(file.setPermissions(QFile::ReadOwner | QFile::ExeOwner));
  }
};

QByteArray _runs(const Family& family, const QString& helper)
{
  return family.path(helper).toUtf8() +
         " 30 & sleep 0.2; echo $!; read line; kill $!\n";
}

void long_program_names_are_not_cut()
{
  const auto name =
      process_name(QString::number(QCoreApplication::applicationPid()));
  check(name == QFileInfo(QCoreApplication::applicationFilePath()).fileName());
  check(name.size() > 15);
}

void missing_process_has_no_name()
{
  check(process_name({}).isEmpty());
  check(process_name("0").isEmpty());
  check(asking_app({}, {}).isEmpty());
}

void program_behind_sudo_is_the_one_asking()
{
  Family family;
  family.script("vpn", "#!/bin/sh\n" + _runs(family, "sudo"));
  check(asking_app(family.start(family.path("vpn"), {}), {}) == "vpn");
}

void script_run_by_name_is_the_one_asking()
{
  Family family;
  family.script("install.sh", _runs(family, "sudo"));
  const auto sudo = family.start("/bin/sh", {family.path("install.sh")});
  check(asking_app(sudo, "/usr/bin/apt") == "install.sh");
}

void one_line_of_shell_is_not_an_app()
{
  Family family;
  const auto line = QString::fromUtf8(_runs(family, "sudo"));
  const auto app = asking_app(family.start("/bin/sh", {"-c", line}), {});
  check(app == process_name(QString::number(QCoreApplication::applicationPid())));
}

void just_recipe_belongs_to_what_runs_it()
{
  Family family;
  const auto line = QString::fromUtf8(_runs(family, "sudo"));
  const auto sudo =
      family.start("/usr/bin/bash", {"-eu", "-o", "pipefail", "-c", line});
  check(asking_app(sudo, {}) ==
        process_name(QString::number(QCoreApplication::applicationPid())));
}

void options_are_not_the_script()
{
  Family family;
  family.script("up.sh", _runs(family, "sudo"));
  const auto sudo =
      family.start("/usr/bin/bash", {"-o", "pipefail", family.path("up.sh")});
  check(asking_app(sudo, {}) == "up.sh");
}

void typed_command_is_the_one_asking()
{
  Family family;
  family.type(family.path("sudo").toUtf8() + " 30 & sleep 0.2; echo $!\n");
  const auto sudo = family.start("/bin/sh", {});
  check(asking_app(sudo, "/usr/bin/apt") == "apt");
  check(asking_app(sudo, {}) ==
        process_name(QString::number(QCoreApplication::applicationPid())));
}

void typed_systemctl_keeps_its_name()
{
  Family family;
  family.type(family.path("systemctl").toUtf8() + " 30 & sleep 0.2; echo $!\n");
  check(asking_app(family.start("/bin/sh", {}), {}) == "systemctl");
}

void typed_pkexec_names_what_it_runs()
{
  Family family;
  family.type(family.path("pkexec").toUtf8() +
              " --follow /dev/null & sleep 0.2; echo $!\n");
  check(asking_app(family.start("/bin/sh", {}), {}) == "null");
}
}

int main(int argc, char** argv)
{
  const QCoreApplication app(argc, argv);
  long_program_names_are_not_cut();
  missing_process_has_no_name();
  program_behind_sudo_is_the_one_asking();
  script_run_by_name_is_the_one_asking();
  one_line_of_shell_is_not_an_app();
  just_recipe_belongs_to_what_runs_it();
  options_are_not_the_script();
  typed_command_is_the_one_asking();
  typed_systemctl_keeps_its_name();
  typed_pkexec_names_what_it_runs();
}
