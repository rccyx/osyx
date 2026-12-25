#ifndef LAUNCHER_ICONS_HPP
#define LAUNCHER_ICONS_HPP

#include <QQuickImageProvider>
#include <QString>
#include <QStringList>
#include <QUrl>

namespace launcher {

[[nodiscard]] bool valid_icon(const QString& name);
[[nodiscard]] QUrl resolve_icon(const QStringList& directories,
                                const QString& basename);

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
