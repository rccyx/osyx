#include "app/app.hpp"

#include "app/window.hpp"
#include "diagnostic.hpp"

#include <QCoreApplication>
#include <QDir>
#include <QGuiApplication>
#include <QLockFile>
#include <QStandardPaths>
#include <QString>
#include <QtCore/qtenvironmentvariables.h>
#include <memory>
#include <ryx/ryx.hpp>
#include <sysexits.h>
#include <utility>

namespace launcher {
namespace {

using diagnostic::exits_with;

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
      .msg<"can't acquire the lock">()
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
            return lock ? open_window(offscreen) : EX_OK;
          },
          ryx::on<"UnsupportedPlatform">(exits_with(EX_UNAVAILABLE)),
          ryx::on<"RuntimeUnavailable">(exits_with(EX_UNAVAILABLE)),
          ryx::on<"LockFailed">(exits_with(EX_IOERR)));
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
      .msg<"can't select the Wayland platform">();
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
          ryx::on<"InvalidArguments">(exits_with(EX_USAGE)),
          ryx::on<"PlatformSelectionFailed">(exits_with(EX_UNAVAILABLE)));
}

}
