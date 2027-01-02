#include "herald/message.hpp"

#include "card/card.hpp"
#include "card/face.hpp"
#include "card/pixels.hpp"
#include "icons/icons.hpp"

#include <QByteArray>
#include <QJsonArray>
#include <QJsonDocument>
#include <QJsonObject>
#include <QJsonParseError>
#include <QJsonValue>
#include <QList>
#include <QString>
#include <QtTypes>
#include <algorithm>
#include <limits>
#include <optional>
#include <ryx/result.hpp>
#include <utility>

namespace notifications {
namespace {

std::optional<quint32> _id(const QJsonObject& from)
{
  const auto id = from["id"].toInteger(0);
  if (id < 1 || id > std::numeric_limits<quint32>::max()) {
    return std::nullopt;
  }
  return static_cast<quint32>(id);
}

ryx::Result<Card, QString> _card(const QJsonObject& from,
                                 const osyx::icons::Icons& icons)
{
  const auto id = _id(from);
  if (!id || !from["title"].isString()) {
    return ryx::err(QStringLiteral("a card needs an id and a title"));
  }
  const auto app = from["app"].toString();
  const auto title = from["title"].toString();
  Card card{.id = *id,
            .time = from["time"].toInteger(),
            .app = app,
            .title = title,
            .body = from["body"].toString(),
            .face = find_face({.app = app,
                               .site = from["site"].toString(),
                               .icon = from["icon"].toString(),
                               .title = title},
                              icons),
            .urgent = from["urgent"].toBool(),
            .progress = std::nullopt};
  if (from.contains("progress")) {
    card.progress = std::clamp(from["progress"].toInt(), 0, 100);
  }
  return ryx::ok(std::move(card));
}

ryx::Result<Message, QString> _arrived(const QJsonObject& from,
                                       const osyx::icons::Icons& icons)
{
  return _card(from["card"].toObject(), icons)
      .transform([&from](Card card) -> Message {
        card.kept = from["kept"].toBool(true);
        card.stays = from["stays"].toBool();
        const auto picture = from["picture"].toObject();
        if (!picture.isEmpty() && card.face.icon.isEmpty()) {
          card.face.picture = pixels_url(picture);
        }
        return Arrived{.card = std::move(card), .popup = from["popup"].toBool()};
      });
}

ryx::Result<Message, QString> _hidden(const QJsonObject& from)
{
  const auto id = _id(from);
  if (!id) {
    return ryx::err(QStringLiteral("hide needs an id"));
  }
  return ryx::ok(Message{Hidden{*id}});
}

ryx::Result<Message, QString> _history(const QJsonObject& from,
                                       const osyx::icons::Icons& icons)
{
  History history;
  const auto cards = from["cards"].toArray();
  history.cards.reserve(cards.size());
  for (const auto& saved : cards) {
    auto card = _card(saved.toObject(), icons);
    if (!card) {
      return ryx::err(card.error());
    }
    history.cards.append(*std::move(card));
  }
  return ryx::ok(Message{std::move(history)});
}

}

ryx::Result<Message, QString> read_message(const QByteArray& line,
                                           const osyx::icons::Icons& icons)
{
  QJsonParseError problem;
  const auto message = QJsonDocument::fromJson(line, &problem).object();
  if (problem.error != QJsonParseError::NoError) {
    return ryx::err(problem.errorString());
  }
  const auto type = message["type"].toString();
  if (type == "card") {
    return _arrived(message, icons);
  }
  if (type == "hide") {
    return _hidden(message);
  }
  if (type == "center") {
    return ryx::ok(Message{Toggled{}});
  }
  if (type == "history") {
    return _history(message, icons);
  }
  return ryx::err("unknown type " + type);
}

}
