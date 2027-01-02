#include "card/pixels.hpp"

#include <QByteArray>
#include <QFile>
#include <QIODevice>
#include <QImage>
#include <QJsonDocument>
#include <QJsonObject>
#include <QJsonValue>
#include <QQuickImageProvider>
#include <QSize>
#include <QString>
#include <QUrl>
#include <Qt>
#include <QtTypes>
#include <cstddef>
#include <cstring>

namespace notifications {
namespace {

QImage _read(const QJsonObject& picture)
{
  constexpr int LARGEST = 16384;
  const auto width = picture["width"].toInt();
  const auto height = picture["height"].toInt();
  const auto stride = picture["stride"].toInt();
  const bool alpha = picture["alpha"].toBool();
  if (width < 1 || height < 1 || width > LARGEST || height > LARGEST ||
      stride < width * (alpha ? 4 : 3))
  {
    return {};
  }
  QFile file(picture["path"].toString());
  if (!file.open(QIODevice::ReadOnly)) {
    return {};
  }
  const auto bytes = file.readAll();
  const auto line = static_cast<qsizetype>(width) * (alpha ? 4 : 3);
  if (bytes.size() < static_cast<qsizetype>(stride) * (height - 1) + line) {
    return {};
  }
  QImage image(width, height,
               alpha ? QImage::Format_RGBA8888 : QImage::Format_RGB888);
  for (int y = 0; y < image.height(); ++y) {
    std::memcpy(image.scanLine(y),
                bytes.constData() + static_cast<qsizetype>(stride) * y,
                static_cast<std::size_t>(line));
  }
  return image;
}

}

QUrl pixels_url(const QJsonObject& picture)
{
  static int serial = 0;
  auto numbered = picture;
  numbered["serial"] = ++serial;
  const auto id = QJsonDocument(numbered).toJson(QJsonDocument::Compact);
  return QUrl("image://pixels/" + QString::fromLatin1(id.toHex()));
}

Pixels::Pixels()
    : QQuickImageProvider(QQuickImageProvider::Image)
{
}

QImage Pixels::requestImage(const QString& id, QSize* size,
                            const QSize& requested_size)
{
  const auto json = QByteArray::fromHex(id.toLatin1());
  auto image = _read(QJsonDocument::fromJson(json).object());
  if (size != nullptr) {
    *size = image.size();
  }
  if (image.isNull() || requested_size.isEmpty()) {
    return image;
  }
  return image.scaled(requested_size, Qt::KeepAspectRatio,
                      Qt::SmoothTransformation);
}

}
