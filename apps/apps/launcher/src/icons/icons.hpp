#ifndef LAUNCHER_ICONS_ICONS_HPP
#define LAUNCHER_ICONS_ICONS_HPP

#include <QQuickImageProvider>
#include <QString>
#include <QStringList>

namespace launcher {

class Icons final : public QQuickImageProvider
{
private:
  QStringList _directories;

public:
  explicit Icons(QStringList directories);
  QImage requestImage(const QString& id, QSize* size,
                      const QSize& requested_size) override;
};

}

#endif
