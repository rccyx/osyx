#include "harness/check.hpp"
#include "window/overlay.hpp"

#include <QGuiApplication>
#include <QSize>
#include <QTest>
#include <QtNumeric>
#include <QtTypes>
#include <cmath>

namespace {
void _check_centered(const QSize& screen)
{
  Overlay overlay(numbered_apps(22));
  overlay.window()->resize(screen);
  const auto* content = overlay.item("launcherContent");
  const auto* backdrop = overlay.item("backdrop");
  const auto width = static_cast<qreal>(screen.width());
  const auto height = static_cast<qreal>(screen.height());
  check(QTest::qWaitFor([&] {
    return qFuzzyCompare(backdrop->width(), width) &&
           qFuzzyCompare(backdrop->height(), height) &&
           content->width() <= (width * 0.70) + 0.01 &&
           content->height() <= (height * 0.76) + 0.01 &&
           std::abs((content->x() * 2) + content->width() - width) <= 1 &&
           std::abs((content->y() * 2) + content->height() - height) <= 1;
  }));
  check(content->width() > 0 && content->height() > 0);
}

void content_is_centered_on_full_hd()
{
  _check_centered({1920, 1080});
}

void content_is_centered_on_a_small_laptop()
{
  _check_centered({1280, 800});
}

void content_is_centered_on_an_ultrawide()
{
  _check_centered({2560, 1080});
}

void content_stops_growing_on_a_huge_screen()
{
  Overlay overlay(numbered_apps(22));
  overlay.window()->resize(3840, 2160);
  const auto* backdrop = overlay.item("backdrop");
  check(QTest::qWaitFor(
      [backdrop] { return qFuzzyCompare(backdrop->width(), 3840.0); }));
  check(qFuzzyCompare(overlay.item("launcherContent")->width(), 1140.0));
}
}

int main(int argc, char** argv)
{
  const QGuiApplication app(argc, argv);
  content_is_centered_on_full_hd();
  content_is_centered_on_a_small_laptop();
  content_is_centered_on_an_ultrawide();
  content_stops_growing_on_a_huge_screen();
}
