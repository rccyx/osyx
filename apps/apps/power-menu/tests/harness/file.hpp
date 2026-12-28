#ifndef POWER_TESTS_FILE_HPP
#define POWER_TESTS_FILE_HPP

#include "harness/check.hpp"

#include <QByteArray>
#include <QIODevice>
#include <QSaveFile>
#include <QString>

inline void write_file(const QString& path, const QByteArray& contents)
{
  QSaveFile file(path);
  check(file.open(QIODevice::WriteOnly));
  check(file.write(contents) == contents.size());
  check(file.commit());
}

#endif
