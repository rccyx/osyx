#ifndef NOTIFICATIONS_CARD_PIXELS_HPP
#define NOTIFICATIONS_CARD_PIXELS_HPP

#include <QImage>
#include <QJsonObject>
#include <QQuickImageProvider>
#include <QSize>
#include <QString>
#include <QUrl>

namespace notifications {

[[nodiscard]] QUrl pixels_url(const QJsonObject& picture);

class Pixels final : public QQuickImageProvider
{
public:
  Pixels();
  QImage requestImage(const QString& id, QSize* size,
                      const QSize& requested_size) override;
};

}

#endif
