#ifndef VOICE_LIBRARY_FOLDER_HPP
#define VOICE_LIBRARY_FOLDER_HPP

#include "library/recording.hpp"

#include <QDir>
#include <QFile>
#include <QFileInfo>
#include <QList>
#include <QString>
#include <QtLogging>
#include <ryx/ryx.hpp>

namespace voice {

struct Trashed
{
  QString name;
  QString path;
};

class Folder final
{
public:
  struct Rename
  {
    QString from;
    QString to;
  };

private:
  QDir _directory;

public:
  explicit Folder(const QDir& directory);

  [[nodiscard]] QList<Recording> recordings() const;
  [[nodiscard]] Recording recording(const QString& name) const;
  [[nodiscard]] QString path(const QString& name) const;
  [[nodiscard]] QString draft(const QString& name) const;
  [[nodiscard]] QString next_name() const;
  [[nodiscard]] QString free_name(const QString& wanted) const;

  [[nodiscard]] auto create() const
  {
    return ryx::run<"FolderFailed">(
               [directory = _directory]() -> ryx::Result<void, QString> {
                 if (!directory.mkpath(".")) {
                   return ryx::err(qt_error_string());
                 }
                 return ryx::ok();
               })
        .msg<"can't create the recordings folder">()
        .ctx(_directory.path());
  }

  [[nodiscard]] auto rename(const Rename& names) const
  {
    return ryx::run<"RenameFailed">(
               [this, names]() -> ryx::Result<QString, QString> {
                 const auto wanted = _file_name(names.to);
                 if (wanted == names.from || wanted.isEmpty()) {
                   return ryx::ok(names.from);
                 }
                 const auto name = free_name(wanted);
                 QFile file(path(names.from));
                 if (!file.rename(path(name))) {
                   return ryx::err(file.errorString());
                 }
                 return ryx::ok(name);
               })
        .msg<"can't rename it">()
        .ctx(names.from);
  }

  [[nodiscard]] auto erase(const QString& name) const
  {
    return ryx::run<"EraseFailed">(
               [path = path(name)]() -> ryx::Result<void, QString> {
                 QFile file(path);
                 if (!file.remove()) {
                   return ryx::err(file.errorString());
                 }
                 return ryx::ok();
               })
        .msg<"can't delete the short recording">()
        .ctx(name);
  }

  [[nodiscard]] auto trash(const QString& name) const
  {
    return ryx::run<"TrashFailed">(
               [name, path = path(name)]() -> ryx::Result<Trashed, QString> {
                 QFile file(path);
                 if (!file.moveToTrash()) {
                   return ryx::err(file.errorString());
                 }
                 return ryx::ok(Trashed{.name = name, .path = file.fileName()});
               })
        .msg<"can't move it to Trash">()
        .ctx(name);
  }

  [[nodiscard]] auto restore(const Trashed& recording) const
  {
    return ryx::run<"RestoreFailed">(
               [this, recording]() -> ryx::Result<QString, QString> {
                 const auto name = free_name(recording.name);
                 QFile file(recording.path);
                 if (!file.rename(path(name))) {
                   return ryx::err(file.errorString());
                 }
                 const QFileInfo gone(recording.path);
                 QFile::remove(gone.dir().filePath("../info/" + gone.fileName() +
                                                   ".trashinfo"));
                 return ryx::ok(name);
               })
        .msg<"can't bring it back">()
        .ctx(recording.name);
  }

private:
  [[nodiscard]] static QString _file_name(const QString& name);
};

}

#endif
