#include "firmware.hpp"

#include "utils/Logger.h"

#include <QByteArray>
#include <QFile>
#include <QProcess>
#include <QString>

namespace osyx {

namespace {

constexpr QLatin1StringView TPM_VERSION{"/sys/class/tpm/tpm0/tpm_version_major"};
constexpr QLatin1StringView SECURE_BOOT{
    "/sys/firmware/efi/efivars/"
    "SecureBoot-8be4df61-93ca-11d2-aa0d-00e098032b8c"};

QByteArray _read(const QString& path)
{
  QFile file(path);
  if (file.open(QIODevice::ReadOnly)) {
    return file.readAll();
  }
  if (file.exists()) {
    cWarning() << "firmware: cannot read" << path << file.errorString();
  }
  return {};
}

}

bool Firmware::ready()
{
  return _read(TPM_VERSION).trimmed() == "2" &&
         _read(SECURE_BOOT).endsWith('\x01');
}

void Firmware::restart()
{
  QProcess::startDetached("systemctl", {"reboot", "--firmware-setup"});
}

}
