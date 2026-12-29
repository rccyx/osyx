#ifndef VOICE_DIAGNOSTIC_HPP
#define VOICE_DIAGNOSTIC_HPP

#include <QDebug>
#include <QString>
#include <QtLogging>
#include <QtTypes>
#include <ryx/ryx.hpp>
#include <string_view>
#include <tuple>

namespace voice::diagnostic {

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
    qCritical().noquote() << "voice-recorder:" << describe(failure);
    return status;
  };
}

[[nodiscard]] auto tells(auto say)
{
  return [say](const auto& failure) {
    qCritical().noquote() << "voice-recorder:" << describe(failure);
    say(text(failure.msg()));
  };
}

}

#endif
