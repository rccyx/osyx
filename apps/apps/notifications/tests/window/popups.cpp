#include "harness/check.hpp"
#include "harness/item.hpp"
#include "window/stage.hpp"

#include <QGuiApplication>
#include <QPoint>
#include <QTest>
#include <Qt>

namespace {
void a_card_opens_the_window_and_a_click_closes_it()
{
  Stage stage;
  check(!stage.popups().isVisible());
  stage.wire().say(R"({"type":"card","popup":true,"card":{"id":5,"title":"Hi"}})");
  check(QTest::qWaitFor([&stage] { return stage.popups().isVisible(); }));
  check(QTest::qWaitFor([&stage] {
    const auto* card = find(stage.popups().contentItem(), "card");
    return card != nullptr && qFuzzyIsNull(card->x());
  }));
  const auto* card = find(stage.popups().contentItem(), "card");
  const auto middle = card->mapToScene({card->width() / 2, card->height() / 2});
  QTest::mouseClick(&stage.popups(), Qt::LeftButton, {}, middle.toPoint());
  auto answer = stage.wire().hear();
  while (answer.contains("hover")) {
    answer = stage.wire().hear();
  }
  check(answer == "{\"id\":5,\"type\":\"click\"}\n");
  check(QTest::qWaitFor([&stage] { return !stage.popups().isVisible(); }));
}

void a_quiet_card_opens_nothing()
{
  Stage stage;
  stage.wire().say(
      R"({"type":"card","popup":false,"card":{"id":5,"title":"Hi"}})");
  QTest::qWait(200);
  check(!stage.popups().isVisible());
}
}

int main(int argc, char** argv)
{
  const QGuiApplication app(argc, argv);
  QGuiApplication::setQuitOnLastWindowClosed(false);
  a_card_opens_the_window_and_a_click_closes_it();
  a_quiet_card_opens_nothing();
}
