#include "library/folder.hpp"

#include "harness/check.hpp"

#include <QDir>
#include <QFile>
#include <QIODevice>
#include <QString>
#include <QTemporaryDir>
#include <ryx/ryx.hpp>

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
  const ryx::Result renamed = folder.rename({.from = "Recording 1", .to = "Idea"});
  check(renamed && *renamed == "Idea 2");
  check(folder.recordings().size() == 2);
}

void keeps_names_inside_the_folder()
{
  const QTemporaryDir directory;
  const voice::Folder folder{QDir(directory.path())};
  _touch(folder.path("Recording 1"));
  const ryx::Result renamed =
      folder.rename({.from = "Recording 1", .to = "../../away"});
  check(renamed && *renamed == "-..-away");
  check(folder.recordings().size() == 1);
}

void says_why_a_rename_failed()
{
  const QTemporaryDir directory;
  const voice::Folder folder{QDir(directory.path())};
  const auto cause = folder.rename({.from = "Never recorded", .to = "Idea"})
                         .match([](const QString&) { return QString(); },
                                ryx::on<"RenameFailed">([](const auto& failure) {
                                  return failure.cause;
                                }));
  check(!cause.isEmpty());
}

}

int main()
{
  never_writes_over_another_recording();
  keeps_names_inside_the_folder();
  says_why_a_rename_failed();
}
