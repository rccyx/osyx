#ifndef POWER_TESTS_HOME_HPP
#define POWER_TESTS_HOME_HPP

#include "harness/check.hpp"
#include "harness/file.hpp"
#include "jobs/store.hpp"

#include <QDir>
#include <QFile>
#include <QFileDevice>
#include <QProcess>
#include <QProcessEnvironment>
#include <QString>
#include <QStringList>
#include <QTemporaryDir>
#include <QTest>

class Home final
{
private:
  QTemporaryDir _directory;

public:
  Home()
  {
    check(_directory.isValid());
    const QDir home(_directory.path());
    check(home.mkpath("runtime/power-menu"));
    check(home.mkpath(".config/osyx/power-menu"));
    check(QFile::setPermissions(home.filePath("runtime"),
                                QFileDevice::ReadOwner | QFileDevice::WriteOwner |
                                    QFileDevice::ExeOwner));
    const auto touch = ("='touch " + marker() + "'\n").toUtf8();
    write_file(home.filePath(".config/osyx/power-menu/config.toml"),
               "[actions]\nlock" + touch + "suspend" + touch + "hibernate" +
                   touch + "reboot" + touch + "shutdown" + touch);
    write_file(home.filePath(".config/osyx/power-menu/theme.toml"),
               "[theme]\nbackground='#101417'\nsurface='#363b40'\n"
               "foreground='#f2f2f2'\nmuted='#c3c5c8'\naccent='#d7dce0'\n"
               "border='#9da4ab'\n");
  }

  [[nodiscard]] QString marker() const
  {
    return _directory.filePath("ran");
  }
  [[nodiscard]] QDir jobs() const
  {
    return {_directory.filePath("runtime/power-menu")};
  }
  void start(QProcess& process, const QStringList& arguments = {}) const
  {
    auto environment = QProcessEnvironment::systemEnvironment();
    environment.insert("HOME", _directory.path());
    environment.insert("XDG_RUNTIME_DIR", _directory.filePath("runtime"));
    environment.insert("QT_QPA_PLATFORM", "offscreen");
    environment.insert("QT_QUICK_BACKEND", "software");
    process.setProcessEnvironment(environment);
    process.start(QStringLiteral(POWER_MENU_EXECUTABLE), arguments);
    check(process.waitForStarted());
  }
  [[nodiscard]] QString start_task(QProcess& process,
                                   const QStringList& command) const
  {
    const power::jobs::Store store(jobs());
    const auto before = store.tasks()->size();
    start(process, QStringList{"task", "--"} + command);
    check(QTest::qWaitFor(
        [&store, before] {
          const auto tasks = store.tasks();
          return tasks && tasks->size() == before + 1;
        },
        5000));
    return store.tasks()->front().toMap()["id"].toString();
  }
};

inline void finish(QProcess& process)
{
  process.closeWriteChannel();
  check(process.waitForFinished(5000));
  check(process.exitStatus() == QProcess::NormalExit);
}

#endif
