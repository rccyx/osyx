#ifndef OSYX_SECRETS_HPP
#define OSYX_SECRETS_HPP

#include <QString>

namespace osyx {

// the recovery key, it opens the disk when the chip won't
[[nodiscard]] QString recovery_key();

// typed once on the blue screen after the install
[[nodiscard]] QString enroll_code();

// a qr code as an image url, one pixel per square
[[nodiscard]] QString qr_image(const QString& text);

} // namespace osyx

#endif
