#ifndef POWER_APP_RUNTIME_HPP
#define POWER_APP_RUNTIME_HPP

#include <QDir>
#include <QStandardPaths>
#include <QString>
#include <ryx/ryx.hpp>

namespace power {

[[nodiscard]] inline auto open_runtime()
{
  return ryx::run<"RuntimeUnavailable">([]() -> ryx::Result<QDir, QString> {
           QDir runtime(
               QStandardPaths::writableLocation(QStandardPaths::RuntimeLocation));
           if (runtime.path() == "." || !runtime.mkpath("power-menu") ||
               !runtime.cd("power-menu"))
           {
             return ryx::err(QStringLiteral("check XDG_RUNTIME_DIR"));
           }
           return ryx::ok(runtime);
         })
      .msg<"runtime directory is unavailable">();
}

}

#endif