#ifndef OSYX_SETTINGS_FAILURE_HPP
#define OSYX_SETTINGS_FAILURE_HPP

#include <QCoreApplication>
#include <QDebug>
#include <QLockFile>
#include <QString>
#include <QtLogging>
#include <QtTypes>
#include <ryx/ryx.hpp>
#include <string_view>
#include <tuple>

namespace osyx::settings {

[[nodiscard]] inline QString reason(std::string_view cause)
{
  return QString::fromUtf8(cause.data(), static_cast<qsizetype>(cause.size()));
}

[[nodiscard]] inline QString reason(const QString& cause)
{
  return cause;
}

[[nodiscard]] inline QString reason(int cause)
{
  return QString::number(cause);
}

[[nodiscard]] inline QString reason(QLockFile::LockError cause)
{
  return cause == QLockFile::PermissionError ? "permission denied"
                                             : "unknown lock error";
}

[[nodiscard]] QString describe(const auto& failure)
{
  auto line = reason(failure.msg()) + ": ";
  std::apply([&line](const auto&... details) { ((line += details + ": "), ...); },
             failure.ctx);
  return line + reason(failure.cause);
}

[[nodiscard]] inline auto exits_with(int status)
{
  return [status](const auto& failure) {
    qCritical().noquote() << QCoreApplication::applicationName() + ":"
                          << describe(failure);
    return status;
  };
}

}

#endif
