#ifndef OSYX_ICONS_ICONS_HPP
#define OSYX_ICONS_ICONS_HPP

#include "icons/names.hpp"

#include <QHash>
#include <QList>
#include <QString>

namespace osyx::icons {

class Icons final
{
private:
  struct Shelf
  {
    Names names;
    QHash<QString, QString> files;
  };
  QList<Shelf> _shelves;

public:
  Icons() = default;
  explicit Icons(const QList<Folder>& folders);

  [[nodiscard]] QString of_program(const QString& name) const;
  [[nodiscard]] QString of_site(const QString& site) const;

private:
  [[nodiscard]] QString _file(const QString& plain_name) const;
  [[nodiscard]] QString _exactly(const QString& name) const;
};

}

#endif
