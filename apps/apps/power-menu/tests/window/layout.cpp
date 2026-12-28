#include "harness/check.hpp"
#include "window/overlay.hpp"

#include <QFile>
#include <QGuiApplication>
#include <QPointF>
#include <QQuickItem>
#include <QString>
#include <QStringList>
#include <cmath>

namespace {
double _left(const QQuickItem* item)
{
  return item->mapToScene(QPointF(0, 0)).x();
}

void _check_row(const Overlay& overlay, const QStringList& order)
{
  const auto* first = overlay.button(order.front());
  const auto* last = overlay.button(order.back());
  auto previous = -1.0;
  for (const auto& action : order) {
    const auto* button = overlay.button(action);
    check(button != nullptr);
    check(_left(button) > previous);
    check(button->width() == first->width());
    previous = _left(button);
  }
  const auto width = _left(last) + last->width() - _left(first);
  check(std::abs(width - 704) < 1);
  const auto middle = _left(first) + (width / 2);
  check(std::abs(middle - (overlay.window()->width() / 2.0)) <= 1);
}

void five_buttons_share_the_row()
{
  const Overlay overlay;
  check(overlay.window()->title() == "power-menu");
  _check_row(overlay, {"lock", "suspend", "hibernate", "reboot", "shutdown"});
  check(overlay.button("lock")->width() == 112);
}

void four_buttons_fill_the_same_row_without_hibernate()
{
  const Overlay overlay(false);
  check(overlay.button("hibernate") == nullptr);
  _check_row(overlay, {"lock", "suspend", "reboot", "shutdown"});
  check(overlay.button("lock")->width() == 140);
}

void every_icon_is_in_the_binary()
{
  for (const auto* name : {"lock", "suspend", "hibernate", "reboot", "shutdown",
                           "schedule", "tasks", "check"})
  {
    check(QFile::exists(":/icons/" + QString(name) + ".svg"));
  }
}
}

int main(int argc, char** argv)
{
  const QGuiApplication app(argc, argv);
  five_buttons_share_the_row();
  four_buttons_fill_the_same_row_without_hibernate();
  every_icon_is_in_the_binary();
}
