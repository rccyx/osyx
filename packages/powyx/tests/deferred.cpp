#include "ui/controller.hpp"
#include "ui/scene.hpp"

#include <QDateTime>
#include <QDir>
#include <QGuiApplication>
#include <QProcess>
#include <QProcessEnvironment>
#include <QQuickItem>
#include <QQuickWindow>
#include <QTemporaryDir>
#include <QTest>
#include <QWheelEvent>
#include <cstdlib>
#include <iostream>
#include <string_view>

namespace {

void _require(bool condition, std::string_view message)
{
  if (!condition) {
    std::cerr << message << '\n';
    std::exit(EXIT_FAILURE);
  }
}

void _duration()
{
  ui::Controller controller(QColor("white"));
  _require(controller.duration() == 300 && controller.hours() == 0 && controller.minutes() == 5 &&
               controller.seconds() == 0,
           "default schedule must be five minutes");
  controller.setUnit(0, 23);
  controller.setUnit(1, 59);
  controller.setUnit(2, 59);
  _require(controller.duration() == 86399, "maximum wheel selection must work");
  controller.setUnit(0, 24);
  controller.setUnit(1, -1);
  controller.setUnit(2, 60);
  controller.setDuration(86400);
  _require(controller.duration() == 86399, "invalid wheel values must not change the duration");
  controller.setDuration(900);
  _require(controller.hours() == 0 && controller.minutes() == 15 && controller.seconds() == 0,
           "preset must replace all wheel values");
  _require(ui::Controller::elapsed(100, 854) == "12m 34s", "elapsed time must format correctly");
}

void _restore_schedule()
{
  const QTemporaryDir directory;
  const jobs::Store store{QDir(directory.path())};
  const jobs::Plan plan{.id = jobs::identifier(),
                        .action = model::Action::shutdown,
                        .task = {},
                        .deadline = QDateTime::currentSecsSinceEpoch() + 300};
  _require(store.arm(plan).has_value(), "schedule must arm");
  auto mutable_store = store;
  ui::Controller controller(QColor("white"), &mutable_store);
  _require(controller.hasPlan() && controller.mode() == "schedule" &&
               controller.armedAction() == "shutdown",
           "reopening must restore scheduled mode and action");
  _require(controller.hours() == 0 && controller.minutes() <= 5 && controller.duration() > 290,
           "countdown units must reflect the saved deadline");
  _require(controller.nowSeconds() > 0, "clock must be initialized");
  QQmlApplicationEngine engine;
  const auto loaded = ui::load(engine, controller);
  _require(loaded.has_value(), "pending schedule scene must load");
  auto* const countdown = (*loaded)->findChild<QQuickItem*>("countdownPanel");
  auto* const cancel = (*loaded)->findChild<QQuickItem*>("cancelSchedule");
  auto* const picker = (*loaded)->findChild<QQuickItem*>("scheduleDropDown");
  _require(countdown != nullptr && cancel != nullptr && picker != nullptr,
           "pending countdown controls must exist");
  _require(countdown->width() == 290 && countdown->height() == 87 &&
               !picker->property("expanded").toBool(),
           "pending view replaces the editable picker");
  _require(cancel->x() > countdown->width(), "cancel must sit outside countdown panel");
  const int before = controller.duration();
  _require(QTest::qWaitFor([&controller, before] { return controller.duration() < before; }, 2200),
           "restored countdown must tick");
  controller.setMode("task");
  _require(controller.mode() == "schedule", "armed schedule must block after-task mode");
  controller.setMode("now");
  controller.setDuration(1);
  controller.activate("lock");
  _require(controller.mode() == "schedule" && controller.duration() > 1 && !controller.selected(),
           "pending plan must block other actions and mode changes");
  _require(store.cancel(plan.id).has_value(), "external cancellation must succeed");
  _require(QTest::qWaitFor([&controller] { return !controller.hasPlan(); }, 2000),
           "external cancellation must update live menu");
  _require(controller.mode() == "now" && controller.armedAction().isEmpty(),
           "cancellation must restore default mode");
}

void _restore_task(const QString& binary)
{
  const QTemporaryDir directory;
  _require(QDir().mkpath(directory.filePath("powyx-jobs")), "runtime directory must exist");
  jobs::Store store{QDir(directory.filePath("powyx-jobs"))};
  QProcess child;
  auto env = QProcessEnvironment::systemEnvironment();
  env.insert("XDG_RUNTIME_DIR", directory.path());
  child.setProcessEnvironment(env);
  child.start(binary, {"task", "--", "/usr/bin/cat"});
  _require(child.waitForStarted(), "supervised process must start");
  _require(QTest::qWaitFor(
               [&store] {
                 const auto tasks = store.tasks();
                 return tasks && tasks->size() == 1;
               },
               3000),
           "task must register");
  const auto tasks = store.tasks();
  _require(tasks && tasks->size() == 1, "task must still run");
  const auto data = tasks->front().toMap();
  const auto task = data.value("id").toString();
  _require(data.value("started").toLongLong() > 0, "running task must record start time");
  const auto id = jobs::identifier();
  _require(store
               .arm({.id = id,
                     .action = model::Action::lock,
                     .task = task,
                     .deadline = 0,
                     .outcome = jobs::Outcome::failure})
               .has_value(),
           "task plan must arm");
  ui::Controller controller(QColor("white"), &store);
  _require(controller.hasPlan() && controller.mode() == "task" &&
               controller.armedAction() == "lock" && controller.task() == task,
           "reopening must restore task selection");
  _require(controller.outcome() == "failure", "reopening must restore outcome");
  _require(controller.taskIndex() == 0, "restored task index must be correct");
  controller.setMode("schedule");
  controller.setMode("now");
  controller.setOutcome("success");
  controller.activate("shutdown");
  _require(controller.mode() == "task" && controller.outcome() == "failure" &&
               controller.armedAction() == "lock" && !controller.selected(),
           "armed task must block schedule, now and outcome changes");
  QQmlApplicationEngine engine;
  const auto loaded = ui::load(engine, controller);
  _require(loaded.has_value(), "task scene must load");
  auto* const list = (*loaded)->findChild<QQuickItem*>("taskList");
  _require(list != nullptr, "task list must be instantiated");
  _require(
      QTest::qWaitFor(
          [list] { return qvariant_cast<QQuickItem*>(list->property("currentItem")) != nullptr; },
          2000),
      "task row must be instantiated");
  auto* const row = qvariant_cast<QQuickItem*>(list->property("currentItem"));
  _require(row->property("selected").toBool() && !row->isEnabled(),
           "restored task row must be selected and immutable");
  _require(row->property("elapsed").toString().endsWith("s"),
           "native QML must display C++ elapsed time");
  auto* const outcome = (*loaded)->findChild<QQuickItem*>("failureOutcome");
  _require(outcome != nullptr && outcome->property("selected").toBool() &&
               outcome->property("locked").toBool(),
           "restored failure chip must be selected and locked");
  auto* const cancel = (*loaded)->findChild<QQuickItem*>("cancelTask");
  auto* const panel = (*loaded)->findChild<QQuickItem*>("taskPanel");
  auto* const dropdown = (*loaded)->findChild<QQuickItem*>("taskDropDown");
  _require(cancel != nullptr && panel != nullptr && dropdown != nullptr && cancel->isVisible(),
           "task cancel must exist even with a single row");
  _require(panel->width() == 365 && panel->height() == 56 &&
               cancel->mapToItem(panel, QPointF{}).x() > panel->width(),
           "compact task list and side controls must be independent");
  _require(QTest::qWaitForWindowExposed(*loaded), "pending task scene must be exposed");
  _require(QTest::qWaitFor(
               [dropdown] {
                 return dropdown->height() >= dropdown->property("contentHeight").toReal() + 13;
               },
               1500),
           "pending task dropdown must expand to include cancel");
  const auto point = cancel->mapToScene(QPointF(cancel->width() / 2, cancel->height() / 2));
  QTest::mouseClick(*loaded, Qt::LeftButton, Qt::NoModifier, point.toPoint());
  _require(!controller.hasPlan() && controller.mode() == "now", "cancel must reset plan");
  _require(child.state() == QProcess::Running, "cancelling plan must not stop command");
  child.closeWriteChannel();
  _require(child.waitForFinished(3000) && child.exitCode() == 0, "task must finish normally");
}

void _task_selection(const QString& binary)
{
  const QTemporaryDir directory;
  _require(QDir().mkpath(directory.filePath("powyx-jobs")), "runtime directory must exist");
  jobs::Store store{QDir(directory.filePath("powyx-jobs"))};
  auto env = QProcessEnvironment::systemEnvironment();
  env.insert("XDG_RUNTIME_DIR", directory.path());
  QProcess first;
  QProcess second;
  first.setProcessEnvironment(env);
  second.setProcessEnvironment(env);
  first.start(binary, {"task", "--", "/usr/bin/cat"});
  _require(first.waitForStarted(), "first task must start");
  ui::Controller controller(QColor("white"), &store);
  controller.setMode("task");
  _require(QTest::qWaitFor([&controller] { return controller.tasks().size() == 1; }, 3000),
           "first task must register");
  const auto first_id = controller.task();
  second.start(binary, {"task", "--", "/usr/bin/cat", "-u"});
  _require(second.waitForStarted(), "second task must start");
  _require(QTest::qWaitFor([&controller] { return controller.tasks().size() == 2; }, 3000),
           "second task must register");
  const auto second_id = controller.task();
  // The refresh timer updates the selected task while qWaitFor processes events.
  // cppcheck-suppress knownConditionTrueFalse
  _require(first_id != second_id && controller.taskIndex() == 0, "newest task is the default");
  _require(!controller.hasPlan() && controller.outcome() == "success", "selection does not arm");
  QQmlApplicationEngine engine;
  const auto loaded = ui::load(engine, controller);
  _require(loaded.has_value(), "task scene must load");
  auto* const list = (*loaded)->findChild<QQuickItem*>("taskList");
  auto* const failure = (*loaded)->findChild<QQuickItem*>("failureOutcome");
  auto* const success = (*loaded)->findChild<QQuickItem*>("successOutcome");
  auto* const dropdown = (*loaded)->findChild<QQuickItem*>("taskDropDown");
  _require(list != nullptr && failure != nullptr && success != nullptr && dropdown != nullptr,
           "native task panel and outcome controls must exist");
  _require(QTest::qWaitForWindowExposed(*loaded), "task scene must be exposed");
  _require(QTest::qWaitFor(
               [dropdown] {
                 return dropdown->height() >= dropdown->property("contentHeight").toReal() + 13;
               },
               1500),
           "task dropdown must expand");
  const auto row_point = list->mapToScene(QPointF(list->width() / 2, list->height() * 0.75));
  QTest::mouseClick(*loaded, Qt::LeftButton, Qt::NoModifier, row_point.toPoint());
  const auto chip_point = failure->mapToScene(QPointF(failure->width() / 2, failure->height() / 2));
  QTest::mouseClick(*loaded, Qt::LeftButton, Qt::NoModifier, chip_point.toPoint());
  _require(success->property("label").toString() == "Succeeds" &&
               failure->property("label").toString() == "Fails" &&
               success->property("iconSource").toUrl().isEmpty() &&
               failure->property("iconSource").toUrl().isEmpty(),
           "outcome choices must be monochrome text");
  _require(failure->property("selected").toBool() && !success->property("selected").toBool(),
           "failure chip must become selected on click");
  _require(controller.task() == first_id && controller.taskIndex() == 1 &&
               controller.outcome() == "failure",
           "manual task and failure must select");
  controller.activate("shutdown");
  _require(controller.pendingAction() == "shutdown", "confirmation must arm");
  first.closeWriteChannel();
  _require(first.waitForFinished(3000), "first task must finish");
  _require(QTest::qWaitFor([&controller] { return controller.tasks().size() == 1; }, 3000),
           "finished task must disappear");
  _require(controller.task() == second_id && controller.pendingAction().isEmpty(),
           "missing selection must reset confirmation and select remaining task");
  second.closeWriteChannel();
  _require(second.waitForFinished(3000), "second task must finish");
}

void _scroll(QQuickWindow* window, QQuickItem* column, const QPoint& pixels, const QPoint& angle)
{
  const auto position = column->mapToScene(QPointF(column->width() / 2, column->height() / 2));
  QTest::mouseMove(window, position.toPoint());
  QWheelEvent event(position, position, pixels, angle, Qt::NoButton, Qt::NoModifier,
                    Qt::ScrollUpdate, false, Qt::MouseEventSynthesizedBySystem);
  QCoreApplication::sendEvent(window, &event);
}

void _schedule_input()
{
  const QTemporaryDir directory;
  jobs::Store store{QDir(directory.path())};
  ui::Controller controller(QColor("white"), &store);
  QQmlApplicationEngine engine;
  const auto loaded = ui::load(engine, controller);
  _require(loaded.has_value(), "schedule scene must load");
  _require(QTest::qWaitForWindowExposed(*loaded), "schedule scene must be exposed");
  controller.setMode("schedule");
  auto* const panel = (*loaded)->findChild<QQuickItem*>("schedulePanel");
  auto* const dropdown = (*loaded)->findChild<QQuickItem*>("scheduleDropDown");
  auto* const minutes = (*loaded)->findChild<QQuickItem*>("minutesColumn");
  auto* const hours = (*loaded)->findChild<QQuickItem*>("hoursColumn");
  auto* const seconds = (*loaded)->findChild<QQuickItem*>("secondsColumn");
  _require(panel != nullptr && dropdown != nullptr && minutes != nullptr && hours != nullptr &&
               seconds != nullptr,
           "all compact wheel elements must exist");
  _require(QTest::qWaitFor(
               [dropdown, minutes] {
                 return dropdown->height() >= dropdown->property("contentHeight").toReal() + 13 &&
                        minutes->hasActiveFocus();
               },
               1500),
           "minutes must initially receive keyboard focus");
  _require(panel->width() == 290 && panel->height() == 165,
           "schedule picker must match approved dimensions");
  _scroll(*loaded, minutes, {}, QPoint(0, -360));
  _require(controller.minutes() == 8, "multi-notch physical scrolling must count every notch");
  _scroll(*loaded, seconds, QPoint(0, -10), QPoint(0, -12));
  _scroll(*loaded, seconds, QPoint(0, -10), QPoint(0, -12));
  _require(controller.seconds() == 1 && seconds->hasActiveFocus(),
           "pixel scroll must focus and step");
  _scroll(*loaded, hours, {}, QPoint(0, -120));
  _require(controller.hours() == 1 && hours->hasActiveFocus() &&
               hours->property("emphasized").toBool(),
           "scroll must emphasize the correct column");
  QTest::keyClick(*loaded, Qt::Key_Right);
  _require(minutes->hasActiveFocus(), "right arrow must move focus to minutes");
  QTest::keyClick(*loaded, Qt::Key_3);
  QTest::keyClick(*loaded, Qt::Key_5);
  _require(controller.minutes() == 35, "typing must jump to a value");
  const auto below = minutes->mapToScene(QPointF(minutes->width() / 2, minutes->height() - 10));
  QTest::mouseClick(*loaded, Qt::LeftButton, Qt::NoModifier, below.toPoint());
  _require(controller.minutes() == 36, "clicking lower digit must step");
  const auto start = minutes->mapToScene(QPointF(minutes->width() / 2, minutes->height() / 2));
  const auto end = minutes->mapToScene(QPointF(minutes->width() / 2, (minutes->height() / 2) - 20));
  QTest::mousePress(*loaded, Qt::LeftButton, Qt::NoModifier, start.toPoint());
  QTest::mouseMove(*loaded, end.toPoint());
  QTest::mouseRelease(*loaded, Qt::LeftButton, Qt::NoModifier, end.toPoint());
  _require(controller.minutes() == 37, "dragging a column must scroll");
}

} // namespace

int main(int argc, char** argv)
{
  QGuiApplication application(argc, argv);
  const auto args = QCoreApplication::arguments();
  _require(args.size() == 3, "expected binary and test name");
  const auto& name = args.at(2);
  if (name == "duration") {
    _duration();
  }
  else if (name == "schedule_input") {
    _schedule_input();
  }
  else if (name == "restore_schedule") {
    _restore_schedule();
  }
  else if (name == "task_selection") {
    _task_selection(args.at(1));
  }
  else if (name == "restore_task") {
    _restore_task(args.at(1));
  }
  else {
    return EXIT_FAILURE;
  }
  return EXIT_SUCCESS;
}
