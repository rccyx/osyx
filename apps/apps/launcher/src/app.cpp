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
#include <QtTypes>
#include <cstdlib>
#include <memory>
#include <ryx/ryx.hpp>
#include <sysexits.h>
#include <tuple>
#include <utility>

namespace launcher {
namespace {

QString _text(const QString& cause)
{
  return cause;
}

QString _text(int cause)
{
  return QString::number(cause);
}

QString _text(const config::ReadError& cause)
{
  return cause.message;
}

QString _text(QLockFile::LockError cause)
{
  return cause == QLockFile::PermissionError ? "permission denied"
                                             : "unknown lock error";
}

int _report(const auto& failure, int status)
{
  const auto message = failure.msg();
  auto report = qCritical().noquote();
  report << "launcher:"
         << QString::fromUtf8(message.data(),
                              static_cast<qsizetype>(message.size())) +
                ":";
  std::apply(
      [&report](const auto&... details) { ((report << details + ":"), ...); },
      failure.ctx);
  report << _text(failure.cause);
  return status;
}

auto _exits_with(int status)
{
  return [status](const auto& failure) {
    return _report(failure, status);
  };
}

auto _load_window(QQmlApplicationEngine& engine)
{
  const QUrl source("qrc:/ui/Main.qml");
  return ryx::run<"WindowLoadFailed">(
             [&engine, source]() -> ryx::Result<QQuickWindow*, QString> {
               engine.load(source);
               const auto roots = engine.rootObjects();
               if (roots.size() != 1) {
                 return ryx::err(QStringLiteral("expected one root object"));
               }
               auto* window = qobject_cast<QQuickWindow*>(roots.front());
               if (window == nullptr) {
                 return ryx::err(QStringLiteral("root is not a window"));
               }
               return ryx::ok(window);
             })
      .msg<"cannot load the window">()
      .ctx(source.toString());
}

auto _show(QQuickWindow& window, bool offscreen)
{
  return ryx::run<"EventLoopFailed">(
             [&window, offscreen]() -> ryx::Result<void, int> {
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
             })
      .msg<"the Qt event loop exited with status">();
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

  return _load_window(engine)
      .next(
          [offscreen](QQuickWindow* window) { return _show(*window, offscreen); })
      .match([] { return EX_OK; },
             ryx::on<"WindowLoadFailed">(_exits_with(EX_SOFTWARE)),
             ryx::on<"EventLoopFailed">(_exits_with(EX_SOFTWARE)));
}

int _open_workspace(bool offscreen)
{
  const QDir settings(QDir::home().filePath(".config/osyx/launcher"));
  WorkspaceConfig workspace{
      .apps = {},
      .icons = {QDir::home().filePath(".config/osyx/icons"),
               QDir::home().filePath(".local/share/osyx/icons")},
      .theme_path = settings.filePath("theme.toml"),
      .theme = {}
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
          ryx::on<"CatalogReadFailed">(_exits_with(EX_IOERR)),
          ryx::on<"CatalogInvalid">(_exits_with(EX_CONFIG)),
          ryx::on<"ThemeReadFailed">(_exits_with(EX_IOERR)),
          ryx::on<"ThemeInvalid">(_exits_with(EX_CONFIG)));
}

auto _check_platform(bool offscreen)
{
  return ryx::run<"UnsupportedPlatform">(
             [offscreen]() -> ryx::Result<void, QString> {
               if (!offscreen && QGuiApplication::platformName() != "wayland") {
                 return ryx::err(QGuiApplication::platformName());
               }
               return ryx::ok();
             })
      .msg<"Wayland required">();
}

auto _find_runtime()
{
  return ryx::run<"RuntimeUnavailable">([]() -> ryx::Result<QString, QString> {
           auto path =
               QStandardPaths::writableLocation(QStandardPaths::RuntimeLocation);
           if (path.isEmpty()) {
             return ryx::err(QStringLiteral("check XDG_RUNTIME_DIR"));
           }
           return ryx::ok(std::move(path));
         })
      .msg<"runtime directory is unavailable">();
}

auto _take_lock(const QString& runtime)
{
  using Lock = std::unique_ptr<QLockFile>;
  const auto path = QDir(runtime).filePath("launcher.lock");
  return ryx::run<"LockFailed">(
             [path]() -> ryx::Result<Lock, QLockFile::LockError> {
               auto lock = std::make_unique<QLockFile>(path);
               lock->setStaleLockTime(0);
               if (lock->tryLock(0)) {
                 return ryx::ok(std::move(lock));
               }
               if (lock->error() == QLockFile::LockFailedError) {
                 return ryx::ok(Lock{});
               }
               return ryx::err(lock->error());
             })
      .msg<"cannot acquire the lock">()
      .ctx(path);
}

int _open()
{
  const bool offscreen = qgetenv("QT_QPA_PLATFORM") == "offscreen";
  return _check_platform(offscreen)
      .next(_find_runtime)
      .next(_take_lock)
      .match(
          [offscreen](const std::unique_ptr<QLockFile>& lock) {
            return lock ? _open_workspace(offscreen) : EX_OK;
          },
          ryx::on<"UnsupportedPlatform">(_exits_with(EX_UNAVAILABLE)),
          ryx::on<"RuntimeUnavailable">(_exits_with(EX_UNAVAILABLE)),
          ryx::on<"LockFailed">(_exits_with(EX_IOERR)));
}

auto _check_arguments(int argc)
{
  return ryx::run<"InvalidArguments">([argc]() -> ryx::Result<void, QString> {
           if (argc != 1) {
             return ryx::err(QStringLiteral("it takes no arguments"));
           }
           return ryx::ok();
         })
      .msg<"usage: launcher">();
}

auto _select_platform()
{
  return ryx::run<"PlatformSelectionFailed">([]() -> ryx::Result<void, QString> {
           if (qEnvironmentVariableIsEmpty("QT_QPA_PLATFORM") &&
               !qputenv("QT_QPA_PLATFORM", "wayland"))
           {
             return ryx::err(qt_error_string());
           }
           return ryx::ok();
         })
      .msg<"cannot select the Wayland platform">();
}

}

int run(int argc, char** argv)
{
  return _check_arguments(argc)
      .next(_select_platform)
      .match(
          [&] {
            const QGuiApplication app(argc, argv);
            QCoreApplication::setApplicationName("launcher");
            return _open();
          },
          ryx::on<"InvalidArguments">(_exits_with(EX_USAGE)),
          ryx::on<"PlatformSelectionFailed">(_exits_with(EX_UNAVAILABLE)));
}

}
