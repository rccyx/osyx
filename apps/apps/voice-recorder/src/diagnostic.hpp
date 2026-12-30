#ifndef VOICE_DIAGNOSTIC_HPP
#define VOICE_DIAGNOSTIC_HPP

#include "settings/failure.hpp"

#include <QCoreApplication>
#include <QDebug>
#include <QString>
#include <QtLogging>

namespace voice::diagnostic {

void report(const auto& failure)
{
  qCritical().noquote() << QCoreApplication::applicationName() + ":"
                        << osyx::settings::describe(failure);
}

void warn(const auto& failure)
{
  qWarning().noquote() << QCoreApplication::applicationName() + ":"
                       << osyx::settings::describe(failure);
}

inline void lost(const QString& stream, const QString& cause)
{
  qWarning().noquote() << QCoreApplication::applicationName() + ": lost the"
                       << stream + ":" << cause;
}

[[nodiscard]] inline auto warns()
{
  return [](const auto& failure) {
    warn(failure);
  };
}

[[nodiscard]] auto told_by(auto& owner)
{
  return [&owner](const auto& failure) {
    report(failure);
    Q_EMIT owner.said(osyx::settings::reason(failure.msg()));
  };
}

}

#endif
