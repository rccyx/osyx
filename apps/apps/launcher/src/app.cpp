#include "app.hpp"

#include "config/config.hpp"
#include "icons.hpp"
#include "workspace.hpp"

#include <QCoreApplication>
#include <QDebug>
#include <QDir>
#include <QGuiApplication>
#include <QLockFile>
#include <QObject>
#include <QQmlApplicationEngine>
#include <QQmlEngine>
#include <QQuickWindow>
#include <QStandardPaths>
#include <QString>
#include <QUrl>
#include <QVariant>
#include <QVector>
#include <QtCore/qcontainerfwd.h>
#include <QtCore/qtenvironmentvariables.h>
#include <QtLogging>
#include <cstdlib>
#include <memory>
#include <ryx/ryx.hpp>
#include <sysexits.h>
#include <utility>

namespace launcher {
namespace {

struct LockError
{
  QString message;
  QLockFile::LockError cause;
};

int _report(const QString& message, int status)
{
  qCritical().noquote() << "launcher:" << message;
  return status;
}

ryx::Result<QQuickWindow*, QString> _load_window(QQmlApplicationEngine& engine)
{
  const QUrl source("qrc:/ui/Main.qml");
  engine.load(source);
  const auto roots = engine.rootObjects();
  if (roots.size() != 1) {
    return ryx::err(source.toString() + ": expected one root object");
  }
  auto* window = qobject_cast<QQuickWindow*>(roots.front());
  if (window == nullptr) {
    return ryx::err(source.toString() + ": root is not a window");
  }
  return ryx::ok(window);
}

ryx::Result<void, int> _show(QQuickWindow& window, bool offscreen)
{
  if (offscreen) {
    window.show();
  }
  else {
    window.showFullScreen();
  }
  const auto status = QGuiApplication::exec();
  if (status != EXIT_SUCCESS) {
    return ryx::err(status);
  }
  return ryx::ok();
}

int _display(WorkspaceConfig config, bool offscreen)
{
  auto icons = std::make_unique<Icons>(config.icons);
  Workspace workspace(std::move(config));
  QQuickWindow::setDefaultAlphaBuffer(true);
  QQmlApplicationEngine engine;
  engine.addImageProvider("launcher-icons", icons.release());
  QQmlEngine::setObjectOwnership(&workspace, QQmlEngine::CppOwnership);
  engine.setInitialProperties({
      {"backend", QVariant::fromValue(&workspace)}
  });

  return ryx::run<"WindowLoadFailed">([&] { return _load_window(engine); })
      .next<"EventLoopFailed">(
          [offscreen](QQuickWindow* window) { return _show(*window, offscreen); })
      .match([] { return EX_OK; },
             ryx::on<"WindowLoadFailed">([](const auto& error) {
               return _report(error.cause, EX_SOFTWARE);
             }),
             ryx::on<"EventLoopFailed">([](const auto& error) {
               return _report("Qt event loop exited with status " +
                                  QString::number(error.cause),
                              EX_SOFTWARE);
             }));
}

int _open_workspace(bool offscreen)
{
  const QDir settings(QDir::home().filePath(".config/osyx/launcher"));
  WorkspaceConfig workspace{
      .apps = {},
      .icons = {settings.filePath("icons"),
               QDir::home().filePath(".local/share/osyx/launcher/icons")},
      .theme_path = settings.filePath("theme.toml"),
      .theme = {}
  };
  const auto unreadable = [](const auto& error) {
    return _report(error.cause.message, EX_IOERR);
  };
  const auto invalid = [](const auto& error) {
    return _report(error.cause, EX_CONFIG);
  };
  return config::load_catalog(settings.filePath("config.toml"))
      .next([&workspace](QVector<App>& apps) {
        workspace.apps = std::move(apps);
        return config::load_theme(workspace.theme_path);
      })
      .match(
          [&workspace, offscreen](const Theme& theme) {
            workspace.theme = theme;
            return _display(std::move(workspace), offscreen);
          },
          ryx::on<"CatalogReadFailed">(unreadable),
          ryx::on<"CatalogInvalid">(invalid),
          ryx::on<"ThemeReadFailed">(unreadable),
          ryx::on<"ThemeInvalid">(invalid));
}

ryx::Result<void, QString> _check_platform(bool offscreen)
{
  if (!offscreen && QGuiApplication::platformName() != "wayland") {
    return ryx::err(QStringLiteral("Wayland required"));
  }
  return ryx::ok();
}

ryx::Result<QString, QString> _runtime_directory()
{
  auto path = QStandardPaths::writableLocation(QStandardPaths::RuntimeLocation);
  if (path.isEmpty()) {
    return ryx::err(QStringLiteral("runtime directory is unavailable"));
  }
  return ryx::ok(std::move(path));
}

ryx::Result<std::unique_ptr<QLockFile>, LockError> _lock(const QString& runtime)
{
  const auto path = QDir(runtime).filePath("launcher.lock");
  auto lock = std::make_unique<QLockFile>(path);
  lock->setStaleLockTime(0);
  if (lock->tryLock(0)) {
    return ryx::ok(std::move(lock));
  }

  const auto cause = lock->error();
  if (cause == QLockFile::LockFailedError) {
    return ryx::ok(std::unique_ptr<QLockFile>{});
  }
  const QString reason = cause == QLockFile::PermissionError
                             ? ": permission denied"
                             : ": unknown lock error";
  return ryx::err(LockError{.message = "cannot acquire lock at " + path + reason,
                            .cause = cause});
}

int _open()
{
  const bool offscreen = qgetenv("QT_QPA_PLATFORM") == "offscreen";
  const auto unavailable = [](const auto& error) {
    return _report(error.cause, EX_UNAVAILABLE);
  };
  return ryx::run<"UnsupportedPlatform">(
             [offscreen] { return _check_platform(offscreen); })
      .next<"RuntimeUnavailable">(_runtime_directory)
      .next<"LockFailed">(_lock)
      .match(
          [offscreen](const std::unique_ptr<QLockFile>& lock) {
            return lock ? _open_workspace(offscreen) : EX_OK;
          },
          ryx::on<"UnsupportedPlatform">(unavailable),
          ryx::on<"RuntimeUnavailable">(unavailable),
          ryx::on<"LockFailed">([](const auto& error) {
            return _report(error.cause.message, EX_IOERR);
          }));
}

ryx::Result<void, QString> _check_arguments(int argc)
{
  if (argc != 1) {
    return ryx::err(QStringLiteral("usage: launcher"));
  }
  return ryx::ok();
}

ryx::Result<void, QString> _select_platform()
{
  if (qEnvironmentVariableIsEmpty("QT_QPA_PLATFORM") &&
      !qputenv("QT_QPA_PLATFORM", "wayland"))
  {
    return ryx::err(QStringLiteral("cannot select Wayland platform"));
  }
  return ryx::ok();
}

}

int run(int argc, char** argv)
{
  return ryx::run<"InvalidArguments">([argc] { return _check_arguments(argc); })
      .next<"PlatformSelectionFailed">(_select_platform)
      .match(
          [&] {
            const QGuiApplication app(argc, argv);
            QCoreApplication::setApplicationName("launcher");
            return _open();
          },
          ryx::on<"InvalidArguments">(
              [](const auto& error) { return _report(error.cause, EX_USAGE); }),
          ryx::on<"PlatformSelectionFailed">([](const auto& error) {
            return _report(error.cause, EX_UNAVAILABLE);
          }));
}

}
