#include "harness/check.hpp"
#include "window/stage.hpp"

#include <QGuiApplication>
#include <QTest>
#include <Qt>

namespace {
void _swipe(const Stage& stage, int steps)
{
  for (int i = 0; i < steps; ++i) {
    stage.turn({
        .pixels = {20, 1},
        .angle = {20, 1},
        .phase = Qt::ScrollUpdate
    });
    QTest::qWait(8);
  }
}

void _lift(const Stage& stage)
{
  stage.turn({.pixels = {}, .angle = {}, .phase = Qt::ScrollEnd});
}

void a_swipe_sideways_removes_the_card()
{
  Stage stage;
  stage.open_center();
  _swipe(stage, 12);
  _lift(stage);
  check(stage.wire().hear() == "{\"id\":2,\"type\":\"remove\"}\n");
}

void a_small_nudge_keeps_it()
{
  Stage stage;
  stage.open_center();
  _swipe(stage, 1);
  QTest::qWait(300);
  stage.turn({
      .pixels = {1, 0},
      .angle = {1, 0},
      .phase = Qt::ScrollUpdate
  });
  _lift(stage);
  QTest::qWait(500);
  check(stage.list().property("count").toInt() == 2);
}
}

int main(int argc, char** argv)
{
  const QGuiApplication app(argc, argv);
  QGuiApplication::setQuitOnLastWindowClosed(false);
  a_swipe_sideways_removes_the_card();
  a_small_nudge_keeps_it();
}
