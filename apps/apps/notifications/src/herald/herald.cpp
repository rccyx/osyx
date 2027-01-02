#include "herald/herald.hpp"

#include "herald/message.hpp"
#include "icons/icons.hpp"

#include <QCoreApplication>
#include <QDebug>
#include <QJsonDocument>
#include <QJsonObject>
#include <QLocalSocket>
#include <QObject>
#include <QtCore/qtmetamacros.h>
#include <QtLogging>
#include <QtTypes>
#include <utility>
#include <variant>

namespace notifications {
namespace {

template <class... Cases> struct Choose : Cases...
{
  using Cases::operator()...;
};

}

Herald::Herald(osyx::icons::Icons icons)
    : _icons(std::move(icons))
{
  connect(&_line, &QLocalSocket::readyRead, this, &Herald::_read);
  connect(&_line, &QLocalSocket::disconnected, this, &Herald::left);
}

void Herald::use(const osyx::icons::Icons& icons)
{
  _icons = icons;
}

void Herald::click(quint32 id)
{
  _say({
      {"type", "click"                },
      {"id",   static_cast<qint64>(id)}
  });
}

void Herald::hover(quint32 id, bool inside)
{
  _say({
      {"type",   "hover"                },
      {"id",     static_cast<qint64>(id)},
      {"inside", inside                 }
  });
}

void Herald::remove(quint32 id)
{
  _say({
      {"type", "remove"               },
      {"id",   static_cast<qint64>(id)}
  });
}

void Herald::clear()
{
  _say({
      {"type", "clear"}
  });
}

void Herald::ask_history()
{
  _say({
      {"type", "history"}
  });
}

void Herald::_read()
{
  while (_line.canReadLine()) {
    const auto message = read_message(_line.readLine(), _icons);
    if (message) {
      _tell(*message);
    }
    else {
      qWarning().noquote() << QCoreApplication::applicationName() +
                                  ": can't understand herald:"
                           << message.error();
    }
  }
}

void Herald::_tell(const Message& message)
{
  std::visit(
      Choose{
          [this](const Arrived& news) { Q_EMIT arrived(news.card, news.popup); },
          [this](const Hidden& news) { Q_EMIT hidden(news.id); },
          [this](const Toggled&) { Q_EMIT toggled(); },
          [this](const History& news) { Q_EMIT remembered(news.cards); }},
      message);
}

void Herald::_say(const QJsonObject& message)
{
  _line.write(QJsonDocument(message).toJson(QJsonDocument::Compact) + '\n');
}

}
