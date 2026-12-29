#include "harness/check.hpp"
#include "window/overlay.hpp"

#include <QCoreApplication>
#include <QGuiApplication>
#include <QList>
#include <QObject>
#include <QPoint>
#include <QQuickItem>
#include <QTest>
#include <QWheelEvent>
#include <Qt>
#include <QtNumeric>
#include <algorithm>

namespace {
QList<QObject*> _entrances(const QQuickItem* item)
{
  auto found = item->findChildren<QObject*>("rise", Qt::FindDirectChildrenOnly);
  for (const auto* child : item->childItems()) {
    found.append(_entrances(child));
  }
  return found;
}

void tab_goes_through_the_pages_and_wraps_to_the_first()
{
  Overlay overlay(numbered_apps(22));
  for (const int page : {1, 2, 0}) {
    QTest::keyClick(overlay.window(), Qt::Key_Tab);
    check(overlay.workspace().page() == page);
  }
}

void shift_tab_goes_from_the_first_page_to_the_last()
{
  Overlay overlay(numbered_apps(22));
  QTest::keyClick(overlay.window(), Qt::Key_Backtab, Qt::ShiftModifier);
  check(overlay.workspace().page() == 2);
}

void dragging_right_goes_back_without_launching()
{
  Overlay overlay(numbered_apps(22));
  overlay.workspace().goTo(1);
  overlay.settle("pageTransition");
  const auto* grid = overlay.item("appGrid");
  const auto from =
      grid->mapToScene({grid->width() / 4, grid->height() / 2}).toPoint();
  const auto to =
      grid->mapToScene({grid->width() * 3 / 4, grid->height() / 2}).toPoint();
  QTest::mousePress(overlay.window(), Qt::LeftButton, Qt::NoModifier, from);
  QTest::mouseMove(overlay.window(), from + QPoint(30, 0));
  QTest::mouseMove(overlay.window(), to);
  QTest::mouseRelease(overlay.window(), Qt::LeftButton, Qt::NoModifier, to);
  check(overlay.workspace().page() == 0);
  check(overlay.workspace().error().isEmpty());
}

void wheel_down_opens_the_next_page()
{
  Overlay overlay(numbered_apps(22));
  const auto* grid = overlay.item("appGrid");
  const auto at =
      grid->mapToScene({grid->width() / 4, grid->height() / 2}).toPoint();
  QWheelEvent wheel(at, overlay.window()->mapToGlobal(at), {}, QPoint(0, -120),
                    Qt::NoButton, Qt::NoModifier, Qt::NoScrollPhase, false);
  QCoreApplication::sendEvent(overlay.window(), &wheel);
  check(overlay.workspace().page() == 1);
}

void changing_page_fades_without_sliding()
{
  Overlay overlay(numbered_apps(22));
  QTest::keyClick(overlay.window(), Qt::Key_Tab);
  check(qFuzzyIsNull(overlay.item("pageContent")->x()));
}

void tiles_only_rise_when_the_launcher_opens()
{
  const auto settled = [](const Overlay& overlay) {
    const auto entrances = _entrances(overlay.window()->contentItem());
    check(!entrances.isEmpty());
    return std::ranges::none_of(entrances, [](const QObject* rise) {
      return rise->property("running").toBool();
    });
  };
  Overlay overlay(numbered_apps(22));
  check(QTest::qWaitFor([&] { return settled(overlay); }));
  QTest::keyClick(overlay.window(), Qt::Key_Tab);
  check(settled(overlay));
  overlay.type("app");
  check(settled(overlay));
}
}

int main(int argc, char** argv)
{
  const QGuiApplication app(argc, argv);
  tab_goes_through_the_pages_and_wraps_to_the_first();
  shift_tab_goes_from_the_first_page_to_the_last();
  dragging_right_goes_back_without_launching();
  wheel_down_opens_the_next_page();
  changing_page_fades_without_sliding();
  tiles_only_rise_when_the_launcher_opens();
}
