#include "app/app.hpp"

#include "app/setup.hpp"
#include "polkit/agent.hpp"
#include "polkit/refusal.hpp"
#include "polkit/session.hpp"
#include "prompt/line.hpp"
#include "prompt/request.hpp"
#include "screen/hyprland.hpp"
#include "screen/turn.hpp"
#include "settings/failure.hpp"
#include "settings/live_theme.hpp"
#include "settings/theme.hpp"
#include "window/box.hpp"

#include <QCoreApplication>
#include <QDir>
#include <QGuiApplication>
#include <QLockFile>
#include <QObject>
#include <QStandardPaths>
#include <QString>
#include <Qt>
#include <QtCore/qtenvironmentvariables.h>
#include <memory>
#include <polkitqt1-subject.h>
#include <ryx/ryx.hpp>
#include <sysexits.h>
#include <utility>

namespace warden {
namespace {

using osyx::settings::exits_with;
using Lock = std::unique_ptr<QLockFile>;

auto _check_arguments(int argc)
{
  return ryx::run<"InvalidArguments">([argc]() -> ryx::Result<void, QString> {
           if (argc != 1) {
             return ryx::err(QStringLiteral("it takes no arguments"));
           }
           return ryx::ok();
         })
      .msg<"usage: warden">();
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
  const auto path = QDir(runtime).filePath("warden.lock");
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

auto _register(polkit::Agent& agent)
{
  return ryx::run<"AgentRefused">([&agent]() -> ryx::Result<void, QString> {
           const PolkitQt1::UnixSessionSubject session(
               QCoreApplication::applicationPid());
           if (!session.isValid()) {
             return ryx::err(QStringLiteral("this isn't a login session"));
           }
           if (!agent.registerListener(session, "/org/osyx/warden")) {
             return ryx::err(
                 QStringLiteral("polkit refused, is another one running?"));
           }
           return ryx::ok();
         })
      .msg<"can't become the password box">();
}

int _serve(osyx::settings::LiveTheme& theme)
{
  polkit::Agent agent;
  const auto turn = screen::turns();
  Line line(
      [](const Request& request, const QString& password) {
        return std::make_unique<polkit::Session>(request, password);
      },
      screen::in_turn(turn, screen::look));
  Box box(theme);
  QObject::connect(&agent, &polkit::Agent::requested, &line, &Line::add);
  QObject::connect(&agent, &polkit::Agent::cancelled, &line, &Line::refuse_all,
                   Qt::QueuedConnection);
  QObject::connect(&line, &Line::opened, &box, &Box::open);
  QObject::connect(&line, &Line::withdrawn, &box, &Box::hide);
  QObject::connect(&line, &Line::left, &box, [turn] { turn->unlock(); });
  QObject::connect(&box, &Box::closed, &line, &Line::advance);
  QObject::connect(&line, &Line::declined, &agent, polkit::note_refusal);
  QObject::connect(&line, &Line::finished, &agent, &polkit::Agent::finish);
  return _register(agent).match(
      [] { return QGuiApplication::exec(); },
      ryx::on<"AgentRefused">(exits_with(EX_UNAVAILABLE)));
}

int _serve_themed()
{
  const auto path = theme_path();
  return osyx::settings::load_theme(path).match(
      [&path](const osyx::settings::Theme& theme) {
        osyx::settings::LiveTheme live(path, theme);
        return _serve(live);
      },
      ryx::on<"ThemeUnreadable">(exits_with(EX_IOERR)),
      ryx::on<"ThemeInvalid">(exits_with(EX_CONFIG)));
}

int _open()
{
  return check_platform()
      .next(_find_runtime)
      .next(_take_lock)
      .match([](const Lock& lock) { return lock ? _serve_themed() : EX_OK; },
             ryx::on<"UnsupportedPlatform">(exits_with(EX_UNAVAILABLE)),
             ryx::on<"RuntimeUnavailable">(exits_with(EX_UNAVAILABLE)),
             ryx::on<"LockFailed">(exits_with(EX_IOERR)));
}

}

int run(int argc, char** argv)
{
  QCoreApplication::setApplicationName("warden");
  return _check_arguments(argc)
      .next(protect_memory)
      .match(
          [&] {
            if (qEnvironmentVariableIsEmpty("QT_QPA_PLATFORM")) {
              qputenv("QT_QPA_PLATFORM", "wayland");
            }
            const QGuiApplication app(argc, argv);
            QGuiApplication::setQuitOnLastWindowClosed(false);
            return _open();
          },
          ryx::on<"InvalidArguments">(exits_with(EX_USAGE)),
          ryx::on<"MemoryUnprotected">(exits_with(EX_OSERR)));
}

}
