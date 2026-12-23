#ifndef INSTALLER_TESTS_FAKE_NMCLI_HPP
#define INSTALLER_TESTS_FAKE_NMCLI_HPP

#include "harness/check.hpp"

#include <QByteArray>
#include <QFile>
#include <QIODevice>
#include <QString>
#include <QStringList>
#include <QTemporaryDir>

class FakeNmcli
{
private:
  QTemporaryDir _folder;

public:
  explicit FakeNmcli(const QByteArray& answer)
  {
    QFile script(_folder.filePath("nmcli"));
    check(script.open(QIODevice::WriteOnly));
    script.write("#!/bin/sh\necho \"$*\" >>\"${0%/*}/calls\"\n" + answer + "\n");
    script.close();
    check(script.setPermissions(QFile::ReadOwner | QFile::WriteOwner |
                                QFile::ExeOwner));
    qputenv("PATH", _folder.path().toUtf8() + ":/usr/bin:/bin");
  }

  [[nodiscard]] QStringList calls() const
  {
    return read("calls");
  }

  [[nodiscard]] QStringList read(const QString& name) const
  {
    QFile file(_folder.filePath(name));
    if (!file.open(QIODevice::ReadOnly)) {
      return {};
    }
    return QString::fromUtf8(file.readAll()).split('\n', Qt::SkipEmptyParts);
  }
};

#endif
