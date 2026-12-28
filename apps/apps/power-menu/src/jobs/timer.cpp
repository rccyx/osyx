#include "jobs/timer.hpp"

#include "jobs/plan.hpp"

#include <QCoreApplication>
#include <QDateTime>
#include <QDebug>
#include <QProcess>
#include <QString>
#include <QStringList>
#include <QtCore/qtenvironmentvariables.h>
#include <array>
#include <ryx/result.hpp>

namespace power::jobs {
namespace {

struct Command
{
  QString program;
  QStringList arguments;
};

ryx::Result<void, QString> _call(const Command& command)
{
  constexpr int START = 2000;
  constexpr int FINISH = 5000;
  QProcess process;
  process.start(command.program, command.arguments);
  if (process.waitForStarted(START) && process.waitForFinished(FINISH) &&
      process.exitStatus() == QProcess::NormalExit && process.exitCode() == 0)
  {
    return ryx::ok();
  }
  const auto complaint =
      QString::fromUtf8(process.readAllStandardError()).trimmed();
  return ryx::err(complaint.isEmpty() ? process.errorString() : complaint);
}

QStringList _environment()
{
  constexpr std::array KEYS{"PATH",
                            "XDG_CONFIG_HOME",
                            "XDG_RUNTIME_DIR",
                            "WAYLAND_DISPLAY",
                            "HYPRLAND_INSTANCE_SIGNATURE",
                            "XDG_CURRENT_DESKTOP",
                            "DBUS_SESSION_BUS_ADDRESS"};
  QStringList arguments;
  for (const auto* name : KEYS) {
    if (qEnvironmentVariableIsSet(name)) {
      arguments.push_back("--setenv=" + QString::fromLatin1(name) + "=" +
                          qEnvironmentVariable(name));
    }
  }
  return arguments;
}

ryx::Result<void, QString> _fire_if_late(const Plan& plan)
{
  if (plan.deadline > QDateTime::currentSecsSinceEpoch() ||
      QProcess::startDetached(QCoreApplication::applicationFilePath(),
                              {"--fire", plan.id}))
  {
    return ryx::ok();
  }
  return ryx::err(QStringLiteral("the time passed and the action couldn't run"));
}

}

ryx::Result<void, QString> start_timer(const Plan& plan)
{
  const auto time = QDateTime::fromSecsSinceEpoch(plan.deadline).toUTC();
  const QStringList unit{
      "--user",
      "--collect",
      "--unit=power-menu-" + plan.id,
      "--on-calendar=" + time.toString("yyyy-MM-dd HH:mm:ss 'UTC'"),
      "--timer-property=AccuracySec=1s",
      "--timer-property=RemainAfterElapse=no",
      "--property=Type=exec",
  };
  const QStringList fire{"--", QCoreApplication::applicationFilePath(), "--fire",
                         plan.id};
  return _call(
             {.program = "systemd-run", .arguments = unit + _environment() + fire})
      .and_then([&plan] { return _fire_if_late(plan); });
}

void stop_timer(const QString& id)
{
  const auto stopped = _call({
      .program = "systemctl",
      .arguments = {"--user", "stop", "power-menu-" + id + ".timer"}
  });
  if (!stopped) {
    qWarning().noquote()
        << "power-menu: the timer is still there, but its action is "
           "cancelled:"
        << stopped.error();
  }
}

}
