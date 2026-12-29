#include "library/folder.hpp"

#include "library/recording.hpp"

#include <QDir>
#include <QFile>
#include <QFileInfo>
#include <QList>
#include <QString>
#include <QtTypes>
#include <ryx/result.hpp>

namespace voice {
namespace {

constexpr auto ENDING = ".opus";

QString _file_name(const QString& name)
{
  constexpr qsizetype LONGEST = 80;
  auto clean = name.simplified();
  clean.replace('/', '-').remove(QChar::Null);
  while (clean.startsWith('.')) {
    clean.remove(0, 1);
  }
  return clean.left(LONGEST).trimmed();
}

Recording _recording(const QFileInfo& file)
{
  return {.name = file.completeBaseName(),
          .changed = file.lastModified(),
          .size = file.size(),
          .waveform = {}};
}

}

Folder::Folder(const QDir& directory)
    : _directory(directory)
{
}

QList<Recording> Folder::recordings() const
{
  QList<Recording> recordings;
  const auto files =
      _directory.entryInfoList({QString("*") + ENDING}, QDir::Files, QDir::Time);
  for (const auto& file : files) {
    recordings.push_back(_recording(file));
  }
  return recordings;
}

Recording Folder::recording(const QString& name) const
{
  return _recording(QFileInfo(path(name)));
}

QString Folder::path(const QString& name) const
{
  return _directory.filePath(name + ENDING);
}

QString Folder::draft(const QString& name) const
{
  return _directory.filePath("." + name + ".draft");
}

QString Folder::next_name() const
{
  int number = 1;
  while (QFile::exists(path("Recording " + QString::number(number)))) {
    ++number;
  }
  return "Recording " + QString::number(number);
}

QString Folder::free_name(const QString& wanted) const
{
  const auto clean = _file_name(wanted);
  if (clean.isEmpty()) {
    return next_name();
  }
  auto name = clean;
  for (int number = 2; QFile::exists(path(name)); ++number) {
    name = clean + " " + QString::number(number);
  }
  return name;
}

ryx::Result<void, QString> Folder::create() const
{
  if (!_directory.mkpath(".")) {
    return ryx::err(_directory.path());
  }
  return ryx::ok();
}

ryx::Result<QString, QString> Folder::rename(const Rename& names) const
{
  if (_file_name(names.to) == names.from || _file_name(names.to).isEmpty()) {
    return ryx::ok(names.from);
  }
  const auto name = free_name(names.to);
  QFile file(path(names.from));
  if (!file.rename(path(name))) {
    return ryx::err(file.errorString());
  }
  return ryx::ok(name);
}

void Folder::erase(const QString& name) const
{
  QFile::remove(path(name));
}

ryx::Result<Trashed, QString> Folder::trash(const QString& name) const
{
  QFile file(path(name));
  if (!file.moveToTrash()) {
    return ryx::err(file.errorString());
  }
  return ryx::ok(Trashed{.name = name, .path = file.fileName()});
}

ryx::Result<QString, QString> Folder::restore(const Trashed& recording) const
{
  const auto name = free_name(recording.name);
  QFile file(recording.path);
  if (!file.rename(path(name))) {
    return ryx::err(file.errorString());
  }
  const QFileInfo gone(recording.path);
  QFile::remove(gone.dir().filePath("../info/" + gone.fileName() + ".trashinfo"));
  return ryx::ok(name);
}

}
