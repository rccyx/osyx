#include "settings/complaint.hpp"

#include <QCoreApplication>
#include <QDebug>
#include <QDir>
#include <QProcess>
#include <QString>
#include <QtLogging>

namespace osyx::settings {

void complain(const Complaint& complaint)
{
  auto file = complaint.file;
  if (file.startsWith(QDir::homePath() + "/")) {
    file.replace(0, QDir::homePath().size(), "~");
  }
  const auto body = file + ": " + complaint.reason;
  const bool sent = QProcess::startDetached(
      "notify-send",
      {"-a", "settings", "-t", "10000", "-h",
       "string:x-canonical-private-synchronous:osyx.settings." + file, "--",
       "settings", body.toHtmlEscaped()});
  if (!sent) {
    qWarning().noquote() << QCoreApplication::applicationName() +
                                ": can't show a card, notify-send is missing";
  }
}

}
