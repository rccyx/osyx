#include "window/stone.hpp"

#include "harness/check.hpp"

#include <QByteArray>
#include <QFile>
#include <QIODevice>
#include <QSignalSpy>
#include <QString>
#include <QTemporaryDir>
#include <QUrl>

namespace {
void _write(const QString& path, const QByteArray& text)
{
  QFile file(path);
  check(file.open(QIODevice::WriteOnly) && file.write(text) == text.size());
}

void a_new_flavor_brings_its_picture()
{
  const QTemporaryDir directory;
  const auto path = directory.filePath("picture.toml");
  notifications::Stone stone(path);
  check(stone.picture().isEmpty());
  const QSignalSpy changed(&stone, &notifications::Stone::changed);
  _write(path, "picture = \"/a/b.jpg\"\n");
  stone.refresh();
  stone.refresh();
  check(stone.picture() == QUrl::fromLocalFile("/a/b.jpg") && changed.size() == 1);
}

void a_broken_file_keeps_the_last_picture()
{
  const QTemporaryDir directory;
  const auto path = directory.filePath("picture.toml");
  _write(path, "picture = \"/a/b.jpg\"\n");
  notifications::Stone stone(path);
  _write(path, "picture = ");
  stone.refresh();
  check(stone.picture() == QUrl::fromLocalFile("/a/b.jpg"));
}
}

int main()
{
  a_new_flavor_brings_its_picture();
  a_broken_file_keeps_the_last_picture();
}
