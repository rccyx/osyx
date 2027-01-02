#ifndef OSYX_ICONS_PICTURES_HPP
#define OSYX_ICONS_PICTURES_HPP

#include "icons/names.hpp"

#include <QImage>
#include <QList>
#include <QQmlEngine>
#include <QQuickImageProvider>
#include <QSize>
#include <QString>
#include <QStringList>

namespace osyx::icons {

class Pictures final : public QQuickImageProvider
{
private:
  QStringList _folders;

public:
  explicit Pictures(const QList<Folder>& folders);
  QImage requestImage(const QString& id, QSize* size,
                      const QSize& requested_size) override;
};

void show_icons(QQmlEngine& engine, const QList<Folder>& folders);

}

#endif
