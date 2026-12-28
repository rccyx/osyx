#include "harness/check.hpp"
#include "window/overlay.hpp"
#include "workspace/workspace.hpp"

#include <QGuiApplication>
#include <QSignalSpy>
#include <QTest>
#include <Qt>

namespace {
void escape_closes_the_window()
{
  Overlay overlay(numbered_apps(1));
  QTest::keyClick(overlay.window(), Qt::Key_Escape);
  check(QTest::qWaitFor([&overlay] { return !overlay.window()->isVisible(); }));
}

void clicking_outside_closes_the_window()
{
  Overlay overlay(numbered_apps(1));
  QTest::mouseClick(overlay.window(), Qt::LeftButton, Qt::NoModifier, {5, 5});
  check(QTest::qWaitFor([&overlay] { return !overlay.window()->isVisible(); }));
}

void second_escape_asks_to_close_only_once()
{
  Overlay overlay(numbered_apps(1));
  const QSignalSpy closed(&overlay.workspace(),
                          &launcher::Workspace::closeRequested);
  overlay.workspace().cancel();
  overlay.workspace().cancel();
  check(closed.size() == 1);
}
}

int main(int argc, char** argv)
{
  const QGuiApplication app(argc, argv);
  escape_closes_the_window();
  clicking_outside_closes_the_window();
  second_escape_asks_to_close_only_once();
}
