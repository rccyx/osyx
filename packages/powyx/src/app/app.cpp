#include "app/app.hpp"

#include "config/config.hpp"
#include "jobs/store.hpp"
#include "jobs/timer.hpp"
#include "platform/exec.hpp"
#include "platform/instance.hpp"
#include "ui/controller.hpp"
#include "ui/scene.hpp"

#include <QCoreApplication>
#include <QGuiApplication>
#include <QQmlApplicationEngine>
#include <QStandardPaths>
#include <QTimer>
#include <chrono>
#include <filesystem>
#include <optional>
#include <utility>

namespace app {

namespace {

constexpr auto THEME_REFRESH = std::chrono::milliseconds(250);

std::filesystem::path _config_directory()
{
  const auto directory = QStandardPaths::writableLocation(QStandardPaths::ConfigLocation);
  return std::filesystem::path(directory.toStdString()) / "osyx/powyx";
}

yx::Result<std::optional<model::Action>> _select(const config::Config& cfg, char** argv)
{
  int argc = 1;
  if (qEnvironmentVariableIsEmpty("QT_QPA_PLATFORM")) {
    qputenv("QT_QPA_PLATFORM", QByteArray("wayland"));
  }

  QGuiApplication application(argc, argv);
  QGuiApplication::setApplicationName(QStringLiteral("powyx"));
  auto store = jobs::Store::open();
  if (!store) {
    return std::unexpected(store.error());
  }
  ui::Controller controller(QColor(QString::fromStdString(cfg.confirm)), &*store);
  QTimer theme;
  theme.setInterval(THEME_REFRESH);
  QObject::connect(&theme, &QTimer::timeout, &controller, [&controller] {
    // keep the last valid color while the theme is rewritten or broken.
    if (const auto confirm = config::load_theme(_config_directory())) {
      controller.setConfirmColor(QColor(QString::fromStdString(*confirm)));
    }
  });
  theme.start();
  QQmlApplicationEngine engine;
  const auto window = ui::load(engine, controller);
  if (!window) {
    return std::unexpected(window.error());
  }

  const int status = QGuiApplication::exec();
  if (status != 0) {
    return std::unexpected(yx::Error{
        .code = yx::ErrorCode::display,
        .message = "power menu event loop exited unexpectedly",
        .detail = std::to_string(status),
    });
  }

  return controller.selected();
}

yx::Result<int> _execute(model::Action action)
{
  auto cfg = config::load(_config_directory());
  if (!cfg) {
    return std::unexpected(cfg.error());
  }
  const auto launched = platform::exec(std::move(cfg->commands.at(model::index(action))));
  if (!launched) {
    return std::unexpected(launched.error());
  }
  return 0;
}

yx::Result<int> _headless(int argc, char** argv)
{
  QCoreApplication application(argc, argv);
  QCoreApplication::setApplicationName(QStringLiteral("powyx"));
  const auto args = QCoreApplication::arguments();
  const bool cancellation = args.size() == 2 && args.at(1) == "cancel";
  if (!cancellation && (args.size() < 3 || (args.at(1) != "task" && args.at(1) != "--fire") ||
                        (args.at(1) == "task" && (args.at(2) != "--" || args.size() < 4)) ||
                        (args.at(1) == "--fire" && args.size() != 3)))
  {
    return std::unexpected(yx::Error{
        .code = yx::ErrorCode::arguments,
        .message = "invalid arguments",
        .detail = "usage: powyx | powyx task -- command [args...] | powyx cancel",
    });
  }
  const auto store = jobs::Store::open();
  if (!store) {
    return std::unexpected(store.error());
  }
  if (cancellation) {
    const auto pending = store->pending();
    if (!pending) {
      return std::unexpected(pending.error());
    }
    const auto& plan = *pending;
    if (plan) {
      const auto cancelled = store->cancel(plan->id);
      if (!cancelled) {
        return std::unexpected(cancelled.error());
      }
      if (plan->task.isEmpty()) {
        jobs::stop_timer(plan->id);
      }
    }
    return 0;
  }
  if (args.at(1) == "--fire") {
    const auto action = store->fire(args.at(2));
    if (!action) {
      return std::unexpected(action.error());
    }
    const auto selected = *action;
    return selected ? _execute(*selected) : yx::Result<int>(0);
  }
  const auto result = store->run(args.mid(3));
  if (!result) {
    return std::unexpected(result.error());
  }
  const auto selected = result->action;
  return selected ? _execute(*selected) : yx::Result<int>(result->status);
}

} // namespace

yx::Result<int> run(int argc, char** argv)
{
  if (argc != 1) {
    return _headless(argc, argv);
  }

  const auto path = platform::instance_path();
  if (!path) {
    return std::unexpected(path.error());
  }
  auto instance = platform::Instance::acquire(*path);
  if (!instance) {
    return std::unexpected(std::move(instance).error());
  }
  if (!*instance) {
    return 0;
  }

  auto cfg = config::load(_config_directory());
  if (!cfg) {
    return std::unexpected(std::move(cfg).error());
  }

  const auto chosen = _select(*cfg, argv);
  if (!chosen) {
    return std::unexpected(chosen.error());
  }

  // hyprlock and long-running custom actions must not retain the menu's instance lock.
  instance->reset();
  const auto action = *chosen;
  if (!action) {
    return 0;
  }

  const auto launched = platform::exec(std::move(cfg->commands.at(model::index(*action))));
  if (!launched) {
    return std::unexpected(launched.error());
  }
  return 0;
}

} // namespace app
