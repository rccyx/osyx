#include "harness/check.hpp"
#include "harness/item.hpp"
#include "window/stage.hpp"

#include <QByteArray>
#include <QDateTime>
#include <QGuiApplication>
#include <QList>
#include <QMetaObject>
#include <QPointF>
#include <QQuickItem>
#include <QTest>
#include <algorithm>
#include <cmath>

namespace {
constexpr int STACK = 30;
constexpr int DAYS = 5;

QByteArray _a_long_stack_over_older_ones()
{
  const auto now = QDateTime::currentSecsSinceEpoch();
  QByteArray cards;
  int id = 0;
  for (int day = DAYS; day > 0; --day) {
    for (int i = 0; i < 2; ++i) {
      cards += R"({"title":"older","id":)" + QByteArray::number(++id) +
               R"(,"time":)" + QByteArray::number(now - day * 86400) + "},";
    }
  }
  for (int i = 0; i < STACK; ++i) {
    cards += R"({"title":"new","id":)" + QByteArray::number(++id) + R"(,"time":)" +
             QByteArray::number(now) + "},";
  }
  return cards.chopped(1);
}

void _open(Stage& stage)
{
  stage.wire().say(R"({"type":"center"})");
  check(stage.wire().hear().contains("history"));
  stage.wire().say(R"({"type":"history","cards":[)" +
                   _a_long_stack_over_older_ones() + "]}");
  check(QTest::qWaitForWindowExposed(&stage.center()));
  QTest::qWait(500);
}

QList<QQuickItem*> _cards_in(QQuickItem& item)
{
  QList<QQuickItem*> cards;
  for (auto* child : item.childItems()) {
    if (child->objectName() == "card") {
      cards.append(child);
    }
    cards += _cards_in(*child);
  }
  return cards;
}

double _sideways(const Stage& stage)
{
  const auto centered = [&stage](const QQuickItem* card) {
    const QPointF middle(card->width() / 2, 0);
    return std::abs(card->mapToItem(&stage.list(), middle).x() -
                    stage.list().width() / 2);
  };
  double most = 0;
  for (const auto* card : _cards_in(stage.list())) {
    most = std::max(most, centered(card));
  }
  return most;
}

double _closest_stacks(const Stage& stage)
{
  QList<double> places;
  for (const auto* card : _cards_in(stage.list())) {
    if (card->isVisible() && card->property("title") == "older") {
      places.append(card->mapToItem(&stage.list(), QPointF()).y());
    }
  }
  std::ranges::sort(places);
  double closest = stage.list().height();
  for (qsizetype i = 1; i < places.size(); ++i) {
    closest = std::min(closest, places.at(i) - places.at(i - 1));
  }
  return closest;
}

double _top(const Stage& stage)
{
  double top = stage.list().height();
  for (const auto* card : _cards_in(stage.list())) {
    top = std::min(top, card->mapToItem(&stage.list(), QPointF()).y());
  }
  return top;
}

void the_older_stacks_rise_together_from_below()
{
  Stage stage;
  _open(stage);
  const auto stacks = stage.cards().rowCount();
  stage.cards().click(0);
  QTest::qWait(700);
  const auto top = _top(stage);
  check(QMetaObject::invokeMethod(&stage.list(), "fold", 0));
  for (int frame = 0; frame < 60; ++frame) {
    QTest::qWait(10);
    check(_sideways(stage) < 1);
    check(_top(stage) > top - 1);
    check(_closest_stacks(stage) > 60);
  }
  check(stage.cards().rowCount() == stacks);
}

void pressing_again_halfway_ends_in_the_right_place()
{
  Stage stage;
  _open(stage);
  const auto stacks = stage.cards().rowCount();
  const auto top = _top(stage);
  for (int round = 0; round < 5; ++round) {
    stage.cards().click(0);
    QTest::qWait(60);
    check(QMetaObject::invokeMethod(&stage.list(), "fold", 0));
    QTest::qWait(60);
  }
  QTest::qWait(900);
  check(std::abs(_top(stage) - top) < 1);
  check(stage.cards().rowCount() == stacks);
}
}

int main(int argc, char** argv)
{
  const QGuiApplication app(argc, argv);
  QGuiApplication::setQuitOnLastWindowClosed(false);
  the_older_stacks_rise_together_from_below();
  pressing_again_halfway_ends_in_the_right_place();
}
