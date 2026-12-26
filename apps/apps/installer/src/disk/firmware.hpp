#ifndef OSYX_FIRMWARE_HPP
#define OSYX_FIRMWARE_HPP

#include <QObject>

namespace osyx {

class Firmware final : public QObject
{
  Q_OBJECT

public:
  using QObject::QObject;

  [[nodiscard]] static bool ready();

  Q_INVOKABLE static void restart();
};

}

#endif
