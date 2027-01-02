#include "harness/check.hpp"
#include "harness/item.hpp"
#include "window/stage.hpp"

#include <QByteArray>
#include <QDateTime>
#include <QGuiApplication>
#include <QQuickItem>
#include <QTest>
#include <Qt>
#include <QtNumeric>

namespace {
constexpr int CARDS = 6;

QByteArray _card_from(int days_ago)
{
  const auto time = QDateTime::currentSecsSinceEpoch() - days_ago * 86400;
  return R"({"title":"card","id":)" + QByteArray::number(CARDS - days_ago) +
         R"(,"time":)" + QByteArray::number(time) + "}";
}

QByteArray _one_card_a_day()
{
  QByteArray cards;
  for (int days = CARDS - 1; days >= 0; --days) {
    cards += _card_from(days) + (days > 0 ? "," : "");
  }
  return cards;
}

void _open(Stage& stage, const QByteArray& cards)
{
  stage.wire().say(R"({"type":"center"})");
  check(stage.wire().hear().contains("history"));
  stage.wire().say(R"({"type":"history","cards":[)" + cards + "]}");
  check(QTest::qWaitFor([&stage] { return stage.center().isVisible(); }));
}

void _close(Stage& stage)
{
  stage.press(Qt::Key_Escape);
  check(QTest::qWaitFor([&stage] { return !stage.center().isVisible(); }));
}

bool _in_place(const Stage& stage)
{
  const auto* content = stage.list().property("contentItem").value<QQuickItem*>();
  for (const auto* row : content->childItems()) {
    const auto parts = row->childItems();
    if (!parts.isEmpty() && !qFuzzyIsNull(parts.first()->y())) {
      return false;
    }
  }
  return true;
}

double _emptiness(const Stage& stage)
{
  const auto* label = find(stage.center().contentItem(), "empty");
  check(label != nullptr);
  return label->opacity();
}

void every_card_is_in_place_each_time_it_opens()
{
  Stage stage;
  for (int round = 0; round < 3; ++round) {
    _open(stage, _one_card_a_day());
    for (int frame = 0; frame < 40; ++frame) {
      check(_in_place(stage));
      check(qFuzzyIsNull(_emptiness(stage)));
      QTest::qWait(10);
    }
    check(stage.list().property("count").toInt() > 1);
    _close(stage);
    QTest::qWait(500);
  }
}

void an_empty_center_says_so_right_away()
{
  Stage stage;
  _open(stage, {});
  check(qFuzzyCompare(_emptiness(stage), 1.0));
}
}

int main(int argc, char** argv)
{
  const QGuiApplication app(argc, argv);
  QGuiApplication::setQuitOnLastWindowClosed(false);
  every_card_is_in_place_each_time_it_opens();
  an_empty_center_says_so_right_away();
}
