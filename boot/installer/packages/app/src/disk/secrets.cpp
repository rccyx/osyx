#include "secrets.hpp"

#include <QBuffer>
#include <QByteArray>
#include <QImage>
#include <QRandomGenerator>
#include <QStringList>
#include <memory>
#include <qrencode.h>

namespace osyx {

namespace {

constexpr int KEY_GROUPS = 8;
constexpr int KEY_GROUP_DIGITS = 6;
constexpr quint32 KEY_GROUP_LIMIT = 1'000'000;
constexpr int CODE_DIGITS = 8;
constexpr quint32 CODE_LIMIT = 100'000'000;
// cameras need this much white around the code
constexpr int QR_MARGIN = 4;

QString _digits(quint32 limit, int width)
{
  const quint32 number = QRandomGenerator::system()->bounded(limit);
  return QString::number(number).rightJustified(width, '0');
}

} // namespace

QString recovery_key()
{
  QStringList groups;
  for (int group = 0; group < KEY_GROUPS; ++group) {
    groups << _digits(KEY_GROUP_LIMIT, KEY_GROUP_DIGITS);
  }
  return groups.join('-');
}

QString enroll_code()
{
  return _digits(CODE_LIMIT, CODE_DIGITS);
}

QString qr_image(const QString& text)
{
  const std::unique_ptr<QRcode, decltype(&QRcode_free)> code(
      QRcode_encodeString(text.toUtf8().constData(), 0, QR_ECLEVEL_M, QR_MODE_8,
                          1),
      &QRcode_free);
  if (code == nullptr) {
    return {};
  }
  const int side = code->width + (2 * QR_MARGIN);
  QImage image(side, side, QImage::Format_RGB32);
  image.fill(Qt::white);
  for (int dot = 0; dot < code->width * code->width; ++dot) {
    if ((code->data[dot] & 1U) != 0) {
      image.setPixelColor((dot % code->width) + QR_MARGIN,
                          (dot / code->width) + QR_MARGIN, Qt::black);
    }
  }
  QByteArray png;
  QBuffer buffer(&png);
  buffer.open(QIODevice::WriteOnly);
  image.save(&buffer, "PNG");
  return "data:image/png;base64," + QString::fromLatin1(png.toBase64());
}

} // namespace osyx
