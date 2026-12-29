#ifndef VOICE_LIBRARY_FOLDER_HPP
#define VOICE_LIBRARY_FOLDER_HPP

#include "library/recording.hpp"

#include <QDir>
#include <QList>
#include <QString>
#include <ryx/result.hpp>

namespace voice {

struct Trashed
{
  QString name;
  QString path;
};

class Folder final
{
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
  [[nodiscard]] ryx::Result<void, QString> create() const;

  struct Rename
  {
    QString from;
    QString to;
  };
  [[nodiscard]] ryx::Result<QString, QString> rename(const Rename& names) const;
  void erase(const QString& name) const;
  [[nodiscard]] ryx::Result<Trashed, QString> trash(const QString& name) const;
  [[nodiscard]] ryx::Result<QString, QString>
  restore(const Trashed& recording) const;
};

}

#endif
