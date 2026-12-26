#ifndef OSYX_FIRMWARE_HPP
#define OSYX_FIRMWARE_HPP

#include <QObject>

namespace osyx {

class Firmware final : public QObject
{
  Q_OBJECT

public:
  using QObject::QObject;

  // a tpm 2.0 is there and secure boot is on
  [[nodiscard]] static bool ready();

  // restarts straight into the computer's own settings
  Q_INVOKABLE void restart() const;
};

} // namespace osyx

#endif
