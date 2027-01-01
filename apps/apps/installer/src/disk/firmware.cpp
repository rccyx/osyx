#include "firmware.hpp"

#include "utils/Logger.h"

#include <QByteArray>
#include <QFile>
#include <QProcess>
#include <QString>
#include <optional>
#include <ryx/ryx.hpp>

namespace osyx {

namespace {

constexpr QLatin1StringView TPM_VERSION{"/sys/class/tpm/tpm0/tpm_version_major"};
constexpr QLatin1StringView SECURE_BOOT{
    "/sys/firmware/efi/efivars/"
    "SecureBoot-8be4df61-93ca-11d2-aa0d-00e098032b8c"};

struct Unread
{
  QString path;
  QString reason;
};

ryx::Result<std::optional<QByteArray>, Unread> _read(const QString& path)
{
  QFile file(path);
  if (file.open(QIODevice::ReadOnly)) {
    return ryx::ok(file.readAll());
  }
  if (!file.exists()) {
    return ryx::ok(std::nullopt);
  }
  return ryx::err(Unread{.path = path, .reason = file.errorString()});
}

}

bool Firmware::ready()
{
  const auto report = [](const auto& failure) {
    cWarning() << "firmware: cannot read" << failure.cause.path
               << failure.cause.reason;
    return false;
  };
  return ryx::run<"ChipUnread">([] {
           return _read(TPM_VERSION)
               .transform([](const std::optional<QByteArray>& version) {
                 return version && version->trimmed() == "2";
               });
         })
      .next<"SecureBootUnread">([](bool chip) {
        return _read(SECURE_BOOT)
            .transform([chip](const std::optional<QByteArray>& state) {
              return chip && state && state->endsWith('\x01');
            });
      })
      .match([](bool on) { return on; }, ryx::on<"ChipUnread">(report),
             ryx::on<"SecureBootUnread">(report));
}

void Firmware::restart()
{
  if (!QProcess::startDetached("systemctl", {"reboot", "--firmware-setup"})) {
    cWarning() << "firmware: cannot start systemctl";
  }
}

}
