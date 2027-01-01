#include "qr.hpp"

#include <QBuffer>
#include <QByteArray>
#include <QColor>
#include <QImage>
#include <QString>
#include <qrencode.h>

namespace osyx {

namespace {

constexpr int QR_MARGIN = 4;

}

QString draw_qr(const QRcode& code, const QColor& ink)
{
  const int side = code.width + (2 * QR_MARGIN);
  QImage image(side, side, QImage::Format_ARGB32);
  image.fill(Qt::transparent);
  for (int dot = 0; dot < code.width * code.width; ++dot) {
    if ((code.data[dot] & 1U) != 0) {
      image.setPixelColor((dot % code.width) + QR_MARGIN,
                          (dot / code.width) + QR_MARGIN, ink);
    }
  }
  QByteArray png;
  QBuffer buffer(&png);
  buffer.open(QIODevice::WriteOnly);
  image.save(&buffer, "PNG");
  return "data:image/png;base64," + QString::fromLatin1(png.toBase64());
}

}
