#ifndef OSYX_SECRETS_HPP
#define OSYX_SECRETS_HPP

#include <QString>

namespace osyx {

[[nodiscard]] QString recovery_key();

[[nodiscard]] QString enroll_code();

[[nodiscard]] QString qr_image(const QString& text);

}

#endif
