#include "harness/check.hpp"
#include "harness/polkit.hpp"
#include "window/desk.hpp"

#include <QElapsedTimer>
#include <QGuiApplication>
#include <QObject>
#include <QQuickWindow>
#include <QTest>
#include <Qt>
#include <QtNumeric>
#include <QtTypes>

namespace {
constexpr qint64 SLOWEST_MS = 2000;
constexpr qreal FIELD = 262;
constexpr int GIVE_UP_MS = 30000;

void typing_widens_the_strip_without_freezing()
{
  Desk desk;
  desk.line().add(request());
  desk.polkit().reader_is_ready();
  desk.wait_until_open();

  const auto wide = desk.item("strip")->width() + FIELD;
  bool drawn = false;
  QObject::connect(desk.window(), &QQuickWindow::frameSwapped, desk.window(),
                   [&desk, &drawn, wide] {
                     drawn =
                         drawn || qFuzzyCompare(desk.item("strip")->width(), wide);
                   });
  QElapsedTimer clock;
  clock.start();
  desk.press(Qt::Key_H);
  check(QTest::qWaitFor([&drawn] { return drawn; }, GIVE_UP_MS));
  check(clock.elapsed() < SLOWEST_MS);
  check(desk.typed() == "h");
}
}

int main(int argc, char** argv)
{
  const QGuiApplication app(argc, argv);
  QGuiApplication::setQuitOnLastWindowClosed(false);
  typing_widens_the_strip_without_freezing();
}
