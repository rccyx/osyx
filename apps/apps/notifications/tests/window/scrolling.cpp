#include "harness/check.hpp"
#include "window/stage.hpp"

#include <QByteArray>
#include <QGuiApplication>
#include <QPoint>
#include <QTest>
#include <Qt>

namespace {
double _place(const Stage& stage)
{
  return stage.list().property("contentY").toDouble();
}

void _open_long(Stage& stage)
{
  stage.wire().say(R"({"type":"center"})");
  check(stage.wire().hear().contains("history"));
  QByteArray cards;
  for (int id = 1; id <= 60; ++id) {
    cards += (id > 1 ? "," : "") + QByteArray(R"({"title":"card","id":)") +
             QByteArray::number(id) + "}";
  }
  stage.wire().say(R"({"type":"history","cards":[)" + cards + "]}");
  check(QTest::qWaitForWindowExposed(&stage.center()));
  check(QTest::qWaitFor([&stage] { return stage.cards().rowCount() == 1; }));
  stage.cards().click(0);
  check(QTest::qWaitFor([&stage] {
    return stage.list().property("contentHeight").toDouble() >
           2 * stage.list().height();
  }));
}

void one_step_of_the_wheel_moves_over_many_frames()
{
  Stage stage;
  _open_long(stage);
  const auto from = _place(stage);
  stage.turn({
      .pixels = {},
      .angle = {0, -120},
      .phase = Qt::NoScrollPhase
  });
  check(QTest::qWaitFor([&] { return _place(stage) > from; }));
  check(_place(stage) < from + 180);
  check(QTest::qWaitFor([&] { return _place(stage) >= from + 189; }));
}

void it_follows_the_finger_and_a_throw_glides_on()
{
  Stage stage;
  _open_long(stage);
  const auto from = _place(stage);
  stage.turn({
      .pixels = {0, -20},
      .angle = {0, -20},
      .phase = Qt::ScrollUpdate
  });
  check(QTest::qWaitFor([&] { return _place(stage) >= from + 30; }));
  for (int i = 0; i < 5; ++i) {
    QTest::qWait(8);
    stage.turn({
        .pixels = {0, -20},
        .angle = {0, -20},
        .phase = Qt::ScrollUpdate
    });
  }
  const auto thrown = _place(stage);
  stage.turn({.pixels = {}, .angle = {}, .phase = Qt::ScrollEnd});
  check(QTest::qWaitFor([&] { return _place(stage) > thrown + 50; }));
}

void a_throw_still_rolls_when_the_finger_lifts_late()
{
  Stage stage;
  _open_long(stage);
  for (int i = 0; i < 6; ++i) {
    stage.turn({
        .pixels = {0, -20},
        .angle = {0, -20},
        .phase = Qt::ScrollUpdate
    });
    QTest::qWait(8);
  }
  QTest::qWait(30);
  const auto thrown = _place(stage);
  stage.turn({.pixels = {}, .angle = {}, .phase = Qt::ScrollEnd});
  check(QTest::qWaitFor([&] { return _place(stage) > thrown + 200; }));
}

void it_scrolls_from_the_far_side_of_the_screen()
{
  Stage stage;
  _open_long(stage);
  const auto from = _place(stage);
  stage.turn(
      {
          .pixels = {},
          .angle = {0, -120},
          .phase = Qt::NoScrollPhase
  },
      {5, 200});
  check(QTest::qWaitFor([&] { return _place(stage) >= from + 189; }));
}

void it_never_goes_past_the_newest_card()
{
  Stage stage;
  _open_long(stage);
  const auto top = stage.list().property("originY").toDouble();
  stage.turn({
      .pixels = {0, 500},
      .angle = {0, 500},
      .phase = Qt::ScrollUpdate
  });
  QTest::qWait(200);
  check(qFuzzyIsNull(_place(stage) - top));
}
}

int main(int argc, char** argv)
{
  const QGuiApplication app(argc, argv);
  QGuiApplication::setQuitOnLastWindowClosed(false);
  one_step_of_the_wheel_moves_over_many_frames();
  it_follows_the_finger_and_a_throw_glides_on();
  a_throw_still_rolls_when_the_finger_lifts_late();
  it_scrolls_from_the_far_side_of_the_screen();
  it_never_goes_past_the_newest_card();
}
