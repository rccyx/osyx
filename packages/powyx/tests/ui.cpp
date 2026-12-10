#include "ui/controller.hpp"
#include "ui/scene.hpp"

#include <QGuiApplication>
#include <QList>
#include <QQuickItem>
#include <QQuickWindow>
#include <QSignalSpy>
#include <QTemporaryDir>
#include <QTest>
#include <QTimer>
#include <QVariant>
#include <QWheelEvent>
#include <algorithm>
#include <array>
#include <cmath>
#include <cstdlib>
#include <iostream>
#include <string_view>

namespace {

using model::Action;

void _require(bool condition, std::string_view message)
{
  if (!condition) {
    std::cerr << message << '\n';
    std::exit(EXIT_FAILURE);
  }
}

template <typename Predicate> QQuickItem* _find_item(QQuickItem* root, const Predicate& predicate)
{
  QList<QQuickItem*> pending{root};
  while (!pending.isEmpty()) {
    auto* const item = pending.takeLast();
    if (predicate(item)) {
      return item;
    }
    pending.append(item->childItems());
  }
  return nullptr;
}

class Scene
{
private:
  QTemporaryDir _directory;
  jobs::Store _store{QDir(_directory.path())};
  ui::Controller _controller{QColor("#E7BE5B"), &_store};
  QQmlApplicationEngine _engine;
  QQuickWindow* _window{};

public:
  Scene()
  {
    const auto loaded = ui::load(_engine, _controller);
    _require(loaded.has_value(), "original QML scene must load");
    _window = *loaded;
    _require(QTest::qWaitForWindowExposed(_window), "QML window must become exposed");
    auto* const last = button(Action::shutdown);
    _require(QTest::qWaitFor([last] { return last->opacity() > 0.99; }, 2500),
             "staggered entry animation must complete");
  }

  [[nodiscard]] QQuickWindow* window() const
  {
    return _window;
  }

  [[nodiscard]] const ui::Controller& controller() const
  {
    return _controller;
  }

  [[nodiscard]] QQuickItem* button(Action action) const
  {
    const auto key = QString::fromUtf8(model::ACTIONS.at(model::index(action)).key);
    auto* const item = _find_item(_window->contentItem(), [&key](const QQuickItem* candidate) {
      return candidate->property("action").toString() == key;
    });
    _require(item != nullptr, "action delegate must exist");
    return item;
  }

  [[nodiscard]] QPoint point(Action action) const
  {
    const auto* const item = button(action);
    const double half = item->width() / 2.0;
    return item->mapToScene(QPointF(half, half)).toPoint();
  }

  void click_mode(const QString& label) const
  {
    auto* const chip = _find_item(_window->contentItem(), [&label](const QQuickItem* item) {
      return item->property("label").toString() == label && item->isVisible();
    });
    _require(chip != nullptr, "mode chip must exist");
    const auto position = chip->mapToScene(QPointF(chip->width() / 2.0, chip->height() / 2.0));
    QSignalSpy frame(_window, &QQuickWindow::frameSwapped);
    QTest::mouseClick(_window, Qt::LeftButton, Qt::NoModifier, position.toPoint());
    _window->requestUpdate();
    _require(frame.wait(1000), "expanded layout must finish polishing");
  }

  void click(Action action) const
  {
    QTest::mouseClick(_window, Qt::LeftButton, Qt::NoModifier, point(action));
  }
};

void _exit_animation()
{
  QTimer watchdog;
  watchdog.setSingleShot(true);
  QObject::connect(&watchdog, &QTimer::timeout, [] { QCoreApplication::exit(EXIT_FAILURE); });
  watchdog.start(2000);
  _require(QGuiApplication::exec() == 0,
           "QML exit animation must complete and quit the event loop");
}

void _qml_loads()
{
  const Scene scene;
  _require(scene.controller().confirmColor() == QColor("#E7BE5B"), "confirmation color must match");
  _require(scene.window()->title() == QStringLiteral("powyx"), "window title must match");
  _require(scene.window()->color().alpha() == 0, "window must preserve transparent background");
  _require(scene.window()->visibility() == QWindow::FullScreen, "window must be fullscreen");
}

void _centered_layout()
{
  const Scene scene;
  const auto* const first = scene.button(Action::lock);
  const auto* const last = scene.button(Action::shutdown);
  _require(first->width() == 140.0 && last->width() == 140.0, "original button size must remain");
  const double center = (scene.point(Action::lock).x() + scene.point(Action::shutdown).x()) / 2.0;
  _require(std::abs(center - (scene.window()->width() / 2.0)) <= 1.0,
           "action row must remain centered");
}

void _embedded_icons()
{
  const Scene scene;
  for (const auto& spec : model::ACTIONS) {
    auto* const icon = _find_item(scene.button(spec.action), [](const QQuickItem* item) {
      return item->property("source").toUrl().path().endsWith(QStringLiteral(".svg"));
    });
    _require(icon != nullptr, "each button must retain its original SVG");
    _require(QTest::qWaitFor([icon] { return icon->property("status").toInt() == 1; }, 1000),
             "embedded SVG must load through the Qt Quick image plugin");
  }
}

void _hover_glow()
{
  const Scene scene;
  auto* const glow = _find_item(scene.button(Action::lock), [](const QQuickItem* item) {
    return item->property("glowRadius").isValid();
  });
  _require(glow != nullptr, "original rectangular glow must exist");
  _require(glow->property("glowRadius").toInt() == 32, "original glow radius must remain");
  QTest::mouseMove(scene.window(), scene.point(Action::lock));
  _require(QTest::qWaitFor([glow] { return glow->opacity() > 0.17; }, 1500),
           "hover must animate the original glow");
  QTest::mouseMove(scene.window(), QPoint(5, 5));
  _require(QTest::qWaitFor([glow] { return glow->opacity() < 0.01; }, 1500),
           "glow must fade out when pointer leaves");
}

void _escape_dismisses()
{
  const Scene scene;
  QTest::keyClick(scene.window(), Qt::Key_Escape);
  _exit_animation();
  _require(!scene.controller().selected(), "escape must cancel without an action");
}

void _backdrop_ignored()
{
  const Scene scene;
  QSignalSpy closed(&scene.controller(), &ui::Controller::closeRequested);
  QTest::mouseClick(scene.window(), Qt::LeftButton, Qt::NoModifier, QPoint(5, 5));
  _require(closed.isEmpty(), "backdrop click must not close the menu");
  scene.click_mode("Schedule");
  _require(scene.controller().mode() == "schedule", "menu must remain interactive");
  QTest::keyClick(scene.window(), Qt::Key_Escape);
  _exit_animation();
  _require(!scene.controller().selected(), "escape must cancel without an action");
}

void _immediate(Action action)
{
  const Scene scene;
  scene.click(action);
  _exit_animation();
  _require(scene.controller().selected() == action, "immediate click must select the action");
}

void _lock_selection()
{
  _immediate(Action::lock);
}

void _suspend_selection()
{
  _immediate(Action::suspend);
}

void _confirmation(Action action)
{
  const Scene scene;
  scene.click(action);
  _require(!scene.controller().selected(), "first destructive click must not execute");
  _require(scene.button(action)->property("confirming").toBool(), "QML must show confirmation");
  scene.click(action);
  _exit_animation();
  _require(scene.controller().selected() == action, "second destructive click must select action");
}

void _reboot_confirmation()
{
  _confirmation(Action::reboot);
}

void _shutdown_confirmation()
{
  _confirmation(Action::shutdown);
}

void _confirmation_expiry()
{
  const Scene scene;
  scene.click(Action::shutdown);
  const auto* const button = scene.button(Action::shutdown);
  _require(button->property("confirming").toBool(), "confirmation must be armed");
  _require(QTest::qWaitFor([button] { return !button->property("confirming").toBool(); }, 4500),
           "C++ timer must clear confirmation in QML");
  _require(!scene.controller().selected(), "timeout must not select the action");
}

void _mode_switch()
{
  const Scene scene;
  _require(scene.controller().mode() == "now", "Now must be the default");
  _require(!scene.controller().hasPlan() && scene.controller().armedAction().isEmpty(),
           "no initial deferred plan");
  scene.click(Action::reboot);
  _require(scene.controller().pendingAction() == "reboot", "reboot must arm");
  scene.click_mode("Schedule");
  _require(scene.controller().mode() == "schedule", "schedule chip must switch mode");
  _require(scene.controller().pendingAction().isEmpty(),
           "switching mode must clear old confirmation");
  auto* const dropdown = _find_item(scene.window()->contentItem(), [](const QQuickItem* item) {
    return item->objectName() == "scheduleDropDown";
  });
  _require(dropdown != nullptr, "schedule dropdown must exist");
  _require(QTest::qWaitFor(
               [dropdown] {
                 return dropdown->height() >= dropdown->property("contentHeight").toReal() + 13;
               },
               1500),
           "schedule must expand");
  scene.click_mode("1h");
  _require(scene.controller().duration() == 3600, "time preset must set duration");
  auto* const wheel = _find_item(scene.window()->contentItem(), [](const QQuickItem* item) {
    return item->objectName() == "minutesWheel";
  });
  _require(wheel != nullptr, "minute wheel must exist");
  _require(QTest::qWaitFor([wheel] { return wheel->property("currentIndex").toInt() == 0; }, 1000),
           "preset must update native wheel");
  const auto position = wheel->mapToScene(QPointF(wheel->width() / 2, wheel->height() / 2));
  QWheelEvent event(position, position, {}, QPoint(0, -120), Qt::NoButton, Qt::NoModifier,
                    Qt::NoScrollPhase, false);
  QCoreApplication::sendEvent(scene.window(), &event);
  _require(QTest::qWaitFor([&scene] { return scene.controller().minutes() == 1; }, 1000),
           "mouse wheel must change selected minute");
  QTest::keyClick(scene.window(), Qt::Key_Down);
  _require(scene.controller().minutes() == 2, "keyboard arrow must change selected minute");
  _require(QTest::qWaitFor(
               [wheel] {
                 auto* const current = qvariant_cast<QQuickItem*>(wheel->property("currentItem"));
                 return current != nullptr &&
                        std::abs(current->mapToItem(wheel, QPointF(0, current->height() / 2)).y() -
                                 (wheel->height() / 2)) < 1.0;
               },
               1500),
           "selected value must snap to center");
  QTest::keyClick(scene.window(), Qt::Key_4);
  QTest::keyClick(scene.window(), Qt::Key_5);
  _require(scene.controller().minutes() == 45, "typing must set minutes");
  QTest::keyClick(scene.window(), Qt::Key_Right);
  QTest::keyClick(scene.window(), Qt::Key_3);
  QTest::keyClick(scene.window(), Qt::Key_0);
  _require(scene.controller().seconds() == 30, "right arrow and digits must set seconds");
  scene.click_mode("Now");
  _require(scene.controller().mode() == "now", "Now chip must restore immediate actions");
}

void _empty_task()
{
  const Scene scene;
  scene.click_mode("After task");
  _require(scene.controller().mode() == "task", "task chip must switch mode");
  scene.click(Action::shutdown);
  scene.click(Action::shutdown);
  _require(!scene.controller().selected(), "missing task must never select immediate action");
  _require(!scene.controller().deferredMessage().isEmpty(), "missing task must show explanation");
  _require(!scene.controller().hasPlan(), "missing task must not arm a power action");
}

struct Test
{
  std::string_view name;
  void (*run)();
};

constexpr std::array TESTS{
    Test{.name = "mode_switch",           .run = _mode_switch          },
    Test{.name = "empty_task",            .run = _empty_task           },
    Test{.name = "qml_loads",             .run = _qml_loads            },
    Test{.name = "centered_layout",       .run = _centered_layout      },
    Test{.name = "embedded_icons",        .run = _embedded_icons       },
    Test{.name = "hover_glow",            .run = _hover_glow           },
    Test{.name = "escape_dismisses",      .run = _escape_dismisses     },
    Test{.name = "backdrop_ignored",      .run = _backdrop_ignored     },
    Test{.name = "lock_selection",        .run = _lock_selection       },
    Test{.name = "suspend_selection",     .run = _suspend_selection    },
    Test{.name = "reboot_confirmation",   .run = _reboot_confirmation  },
    Test{.name = "shutdown_confirmation", .run = _shutdown_confirmation},
    Test{.name = "confirmation_expiry",   .run = _confirmation_expiry  },
};

} // namespace

int main(int argc, char** argv)
{
  QGuiApplication application(argc, argv);
  _require(argc == 2, "expected test name");
  const std::string_view name(argv[1]);
  const auto* const test = std::find_if(
      TESTS.begin(), TESTS.end(), [name](const Test& candidate) { return candidate.name == name; });
  if (test == TESTS.end()) {
    return EXIT_FAILURE;
  }
  test->run();
  return EXIT_SUCCESS;
}
