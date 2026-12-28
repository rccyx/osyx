#include "action/hibernation.hpp"

#include <QDBusConnection>
#include <QDBusMessage>
#include <QDBusReply>
#include <QString>

namespace power {

bool can_hibernate()
{
  constexpr int TIMEOUT = 500;
  const auto question = QDBusMessage::createMethodCall(
      "org.freedesktop.login1", "/org/freedesktop/login1",
      "org.freedesktop.login1.Manager", "CanHibernate");
  const QDBusReply<QString> answer =
      QDBusConnection::systemBus().call(question, QDBus::Block, TIMEOUT);
  return answer.isValid() &&
         (answer.value() == "yes" || answer.value() == "challenge");
}

}
