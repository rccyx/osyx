#include "harness/check.hpp"
#include "window/stage.hpp"

#include <QGuiApplication>
#include <QTest>
#include <Qt>

namespace {
void delete_removes_the_picked_card()
{
  Stage stage;
  stage.open_center();
  stage.press(Qt::Key_Down);
  stage.press(Qt::Key_Down);
  stage.press(Qt::Key_Delete);
  check(stage.wire().hear() == "{\"id\":1,\"type\":\"remove\"}\n");
}

void enter_clicks_the_picked_card()
{
  Stage stage;
  stage.open_center();
  stage.press(Qt::Key_Down);
  stage.press(Qt::Key_Return);
  check(stage.wire().hear() == "{\"id\":2,\"type\":\"click\"}\n");
}

void c_clears_everything()
{
  Stage stage;
  stage.open_center();
  stage.press(Qt::Key_C);
  check(stage.wire().hear() == "{\"type\":\"clear\"}\n");
}

void escape_closes_the_center()
{
  Stage stage;
  stage.open_center();
  stage.press(Qt::Key_Escape);
  check(QTest::qWaitFor([&stage] { return !stage.center().isVisible(); }));
}

void the_same_shortcut_closes_it_too()
{
  Stage stage;
  stage.open_center();
  stage.wire().say(R"({"type":"center"})");
  check(QTest::qWaitFor([&stage] { return !stage.center().isVisible(); }));
}
}

int main(int argc, char** argv)
{
  const QGuiApplication app(argc, argv);
  QGuiApplication::setQuitOnLastWindowClosed(false);
  delete_removes_the_picked_card();
  enter_clicks_the_picked_card();
  c_clears_everything();
  escape_closes_the_center();
  the_same_shortcut_closes_it_too();
}
