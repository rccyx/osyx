#include "library/folder.hpp"

#include "harness/check.hpp"

#include <QDir>
#include <QFile>
#include <QIODevice>
#include <QString>
#include <QTemporaryDir>

namespace {

void _touch(const QString& path)
{
  QFile file(path);
  check(file.open(QIODevice::WriteOnly));
}

void never_writes_over_another_recording()
{
  const QTemporaryDir directory;
  const voice::Folder folder{QDir(directory.path())};
  _touch(folder.path("Recording 1"));
  _touch(folder.path("Idea"));
  check(folder.next_name() == "Recording 2");
  check(*folder.rename({.from = "Recording 1", .to = "Idea"}) == "Idea 2");
  check(folder.recordings().size() == 2);
}

void keeps_names_inside_the_folder()
{
  const QTemporaryDir directory;
  const voice::Folder folder{QDir(directory.path())};
  _touch(folder.path("Recording 1"));
  check(*folder.rename({.from = "Recording 1", .to = "../../away"}) == "-..-away");
  check(folder.recordings().size() == 1);
}

}

int main()
{
  never_writes_over_another_recording();
  keeps_names_inside_the_folder();
}
