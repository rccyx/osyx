#ifndef OSYX_QR_HPP
#define OSYX_QR_HPP

#include <QColor>
#include <QString>
#include <cerrno>
#include <memory>
#include <qrencode.h>
#include <ryx/ryx.hpp>
#include <system_error>

namespace osyx {

[[nodiscard]] QString draw_qr(const QRcode& code, const QColor& ink);

[[nodiscard]] inline auto qr_image(const QString& text, const QColor& ink)
{
  return ryx::run<"QrNotEncoded">(
      [text, ink]() -> ryx::Result<QString, std::errc> {
        const std::unique_ptr<QRcode, decltype(&QRcode_free)> code(
            QRcode_encodeString(text.toUtf8().constData(), 0, QR_ECLEVEL_M,
                                QR_MODE_8, 1),
            &QRcode_free);
        if (code == nullptr) {
          return ryx::err(static_cast<std::errc>(errno));
        }
        return ryx::ok(draw_qr(*code, ink));
      });
}

}

#endif
