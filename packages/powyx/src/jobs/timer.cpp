#include "jobs/timer.hpp"

#include <QCoreApplication>
#include <QDateTime>
#include <QProcess>
#include <QProcessEnvironment>
#include <array>

namespace jobs {

namespace {

yx::Result<void> _invoke(const QString& program, const QStringList& args)
{
  QProcess process;
  process.start(program, args);
  if (process.waitForStarted(2000) && process.waitForFinished(5000) &&
      process.exitStatus() == QProcess::NormalExit && process.exitCode() == 0)
  {
    return {};
  }
  if (process.state() != QProcess::NotRunning) {
    process.kill();
    process.waitForFinished(1000);
  }
  auto detail = QString::fromUtf8(process.readAllStandardError()).trimmed();
  if (detail.isEmpty()) {
    detail = process.errorString();
  }
  return std::unexpected(yx::Error{
      .code = yx::ErrorCode::deferred,
      .message = "systemd user timer request failed",
      .detail = detail.toStdString(),
  });
}

} // namespace

yx::Result<void> start_timer(const Plan& plan)
{
  const auto time = QDateTime::fromSecsSinceEpoch(plan.deadline).toUTC();
  QStringList args{
      "--user",
      "--collect",
      "--unit=powyx-" + plan.id,
      "--on-calendar=" + time.toString("yyyy-MM-dd HH:mm:ss 'UTC'"),
      "--timer-property=AccuracySec=1s",
      "--timer-property=RemainAfterElapse=no",
      "--property=Type=exec",
  };
  const auto environment = QProcessEnvironment::systemEnvironment();
  constexpr std::array keys{"PATH",
                            "XDG_CONFIG_HOME",
                            "XDG_RUNTIME_DIR",
                            "WAYLAND_DISPLAY",
                            "HYPRLAND_INSTANCE_SIGNATURE",
                            "XDG_CURRENT_DESKTOP",
                            "DBUS_SESSION_BUS_ADDRESS"};
  for (const auto* const key : keys) {
    if (environment.contains(QString::fromUtf8(key))) {
      args.append("--setenv=" + QString::fromUtf8(key) + "=" +
                  environment.value(QString::fromUtf8(key)));
    }
  }
  args.append({"--", QCoreApplication::applicationFilePath(), "--fire", plan.id});
  const auto result = _invoke("systemd-run", args);
  if (result && plan.deadline <= QDateTime::currentSecsSinceEpoch()) {
    // A one-second deadline may elapse while the transient unit is being created.
    // The claim in Store::fire prevents both callbacks from executing the action.
    const bool launched =
        QProcess::startDetached(QCoreApplication::applicationFilePath(), {"--fire", plan.id});
    if (!launched) {
      return std::unexpected(yx::Error{.code = yx::ErrorCode::deferred,
                                       .message = "cannot dispatch elapsed timer",
                                       .detail = plan.id.toStdString()});
    }
  }
  return result;
}

void stop_timer(const QString& id)
{
  // the plan is invalidated before asking systemd to remove the timer.
  const auto result = _invoke("systemctl", {"--user", "stop", "powyx-" + id + ".timer"});
  if (!result) {
    qWarning("powyx: timer cleanup failed; the cancelled action cannot execute");
  }
}

} // namespace jobs
