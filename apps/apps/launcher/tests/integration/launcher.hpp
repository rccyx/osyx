#ifndef LAUNCHER_TESTS_LAUNCHER_HPP
#define LAUNCHER_TESTS_LAUNCHER_HPP

#include "harness/check.hpp"
#include "harness/file.hpp"

#include <QByteArray>
#include <QDir>
#include <QFile>
#include <QFileDevice>
#include <QProcess>
#include <QString>
#include <QStringList>
#include <QTemporaryDir>

class Home final
{
private:
  QTemporaryDir _directory;

public:
  Home()
  {
    check(_directory.isValid());
    const QDir home(_directory.path());
    check(home.mkpath("runtime") && home.mkpath(".config/osyx/launcher"));
    check(QFile::setPermissions(home.filePath("runtime"),
                                QFileDevice::ReadOwner | QFileDevice::WriteOwner |
                                    QFileDevice::ExeOwner));
  }

  void write_settings(const QString& name, const QByteArray& contents) const
  {
    write_file(_directory.filePath(".config/osyx/launcher/" + name), contents);
  }
  void use_shipped_theme() const
  {
    QFile theme(QStringLiteral(LAUNCHER_SOURCE_DIR "/config/theme.toml"));
    check(theme.open(QIODevice::ReadOnly));
    write_settings("theme.toml", theme.readAll());
  }
  [[nodiscard]] QString lock() const
  {
    return _directory.filePath("runtime/launcher.lock");
  }
  [[nodiscard]] QString error_log() const
  {
    return _directory.filePath("runtime/osyx/launcher.log");
  }
  void start(QProcess& process, const QStringList& arguments = {}) const
  {
    auto environment = QProcessEnvironment::systemEnvironment();
    environment.insert("HOME", _directory.path());
    environment.insert("XDG_RUNTIME_DIR", _directory.filePath("runtime"));
    environment.insert("QT_QPA_PLATFORM", "offscreen");
    environment.insert("QT_QUICK_BACKEND", "software");
    process.setProcessEnvironment(environment);
    process.start(QStringLiteral(LAUNCHER_EXECUTABLE), arguments);
    check(process.waitForStarted());
  }
};

#endif
