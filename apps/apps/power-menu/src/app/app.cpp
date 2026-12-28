#include "app/app.hpp"

#include "action/action.hpp"
#include "app/command.hpp"
#include "app/perform.hpp"
#include "app/runtime.hpp"
#include "app/window.hpp"
#include "diagnostic.hpp"

#include <QCoreApplication>
#include <QDir>
#include <QGuiApplication>
#include <QLockFile>
#include <QString>
#include <QtCore/qtenvironmentvariables.h>
#include <memory>
#include <optional>
#include <ryx/ryx.hpp>
#include <sysexits.h>
#include <utility>

namespace power {
namespace {

using Lock = std::unique_ptr<QLockFile>;

auto _check_platform()
{
  return ryx::run<"UnsupportedPlatform">([]() -> ryx::Result<void, QString> {
           const auto platform = QGuiApplication::platformName();
           if (platform != "wayland" && platform != "offscreen") {
             return ryx::err(platform);
           }
           return ryx::ok();
         })
      .msg<"Wayland required">();
}

auto _take_lock(const QDir& runtime)
{
  return ryx::run<"LockFailed">([path = runtime.filePath("menu.lock")]()
                                    -> ryx::Result<Lock, QLockFile::LockError> {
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
      .msg<"can't acquire the lock">();
}

int _open(std::optional<Action>& chosen)
{
  using diagnostic::exits_with;
  QDir runtime;
  return _check_platform()
      .next(open_runtime)
      .next([&runtime](const QDir& directory) {
        runtime = directory;
        return _take_lock(directory);
      })
      .match(
          [&](const Lock& lock) { return lock ? choose(runtime, chosen) : EX_OK; },
          ryx::on<"UnsupportedPlatform">(exits_with(EX_UNAVAILABLE)),
          ryx::on<"RuntimeUnavailable">(exits_with(EX_UNAVAILABLE)),
          ryx::on<"LockFailed">(exits_with(EX_IOERR)));
}

int _menu(int argc, char** argv)
{
  std::optional<Action> chosen;
  int status = EX_OK;
  {
    const QGuiApplication app(argc, argv);
    QCoreApplication::setApplicationName("power-menu");
    status = _open(chosen);
  }
  return chosen && status == EX_OK ? perform(*chosen) : status;
}

}

int run(int argc, char** argv)
{
  if (argc > 1) {
    const QCoreApplication app(argc, argv);
    return run_command(QCoreApplication::arguments().mid(1));
  }
  if (qEnvironmentVariableIsEmpty("QT_QPA_PLATFORM")) {
    qputenv("QT_QPA_PLATFORM", "wayland");
  }
  return _menu(argc, argv);
}

}
