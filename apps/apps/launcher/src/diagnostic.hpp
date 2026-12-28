#ifndef LAUNCHER_DIAGNOSTIC_HPP
#define LAUNCHER_DIAGNOSTIC_HPP

#include <QDebug>
#include <QLockFile>
#include <QString>
#include <QtLogging>
#include <QtTypes>
#include <ryx/ryx.hpp>
#include <string_view>
#include <tuple>

namespace launcher::diagnostic {

[[nodiscard]] inline QString text(std::string_view message)
{
  return QString::fromUtf8(message.data(), static_cast<qsizetype>(message.size()));
}

[[nodiscard]] inline QString text(const QString& cause)
{
  return cause;
}

[[nodiscard]] inline QString text(int cause)
{
  return QString::number(cause);
}

[[nodiscard]] inline QString text(QLockFile::LockError cause)
{
  return cause == QLockFile::PermissionError ? "permission denied"
                                             : "unknown lock error";
}

[[nodiscard]] QString describe(const auto& failure)
{
  auto line = text(failure.msg()) + ": ";
  std::apply([&line](const auto&... details) { ((line += details + ": "), ...); },
             failure.ctx);
  return line + text(failure.cause);
}

[[nodiscard]] inline auto exits_with(int status)
{
  return [status](const auto& failure) {
    qCritical().noquote() << "launcher:" << describe(failure);
    return status;
  };
}

}

#endif
