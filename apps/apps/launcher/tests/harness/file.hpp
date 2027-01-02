#ifndef LAUNCHER_TESTS_FILE_HPP
#define LAUNCHER_TESTS_FILE_HPP

#include "harness/check.hpp"

#include <QByteArray>
#include <QDir>
#include <QFileInfo>
#include <QIODevice>
#include <QSaveFile>
#include <QString>

inline void write_file(const QString& path, const QByteArray& contents)
{
  check(QDir().mkpath(QFileInfo(path).path()));
  QSaveFile file(path);
  check(file.open(QIODevice::WriteOnly));
  check(file.write(contents) == contents.size());
  check(file.commit());
}

#endif
