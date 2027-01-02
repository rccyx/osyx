#ifndef NOTIFICATIONS_HERALD_HERALD_HPP
#define NOTIFICATIONS_HERALD_HERALD_HPP

#include "card/card.hpp"
#include "herald/message.hpp"
#include "icons/icons.hpp"

#include <QJsonObject>
#include <QList>
#include <QLocalSocket>
#include <QObject>
#include <QString>
#include <QtTypes>
#include <ryx/ryx.hpp>
#include <sys/socket.h>

namespace notifications {

class Herald final : public QObject
{
  Q_OBJECT
private:
  osyx::icons::Icons _icons;
  QLocalSocket _line;

public:
  explicit Herald(osyx::icons::Icons icons);

  [[nodiscard]] auto listen(int descriptor)
  {
    return ryx::run<"HeraldMissing">([this,
                                      descriptor]() -> ryx::Result<void, QString> {
             int kind = 0;
             socklen_t size = sizeof(kind);
             if (getsockopt(descriptor, SOL_SOCKET, SO_TYPE, &kind, &size) != 0) {
               return ryx::err(qt_error_string());
             }
             if (!_line.setSocketDescriptor(descriptor)) {
               return ryx::err(_line.errorString());
             }
             return ryx::ok();
           })
        .msg<"herald starts this, try systemctl --user start herald">();
  }

  void use(const osyx::icons::Icons& icons);
  void click(quint32 id);
  void hover(quint32 id, bool inside);
  void remove(quint32 id);
  void clear();
  void ask_history();

Q_SIGNALS:
  void arrived(const notifications::Card& card, bool popup);
  void hidden(quint32 id);
  void toggled();
  void remembered(const QList<notifications::Card>& cards);
  void left();

private:
  void _read();
  void _tell(const Message& message);
  void _say(const QJsonObject& message);
};

}

#endif
