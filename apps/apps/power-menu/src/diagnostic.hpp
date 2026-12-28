#ifndef POWER_DIAGNOSTIC_HPP
#define POWER_DIAGNOSTIC_HPP

#include <QDebug>
#include <QJsonParseError>
#include <QLockFile>
#include <QString>
#include <QtLogging>
#include <QtTypes>
#include <ryx/ryx.hpp>
#include <string_view>
#include <tuple>
#include <variant>

namespace power::diagnostic {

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

[[nodiscard]] inline QString text(const QJsonParseError& cause)
{
  return cause.errorString();
}

[[nodiscard]] inline QString text(QLockFile::LockError cause)
{
  switch (cause) {
    case QLockFile::LockFailedError:
      return "another power-menu is using it";
    case QLockFile::PermissionError:
      return "permission denied";
    case QLockFile::NoError:
    case QLockFile::UnknownError:
      break;
  }
  return "unknown lock error";
}

template <class... Failures>
[[nodiscard]] QString text(const std::variant<Failures...>& failures);

[[nodiscard]] QString describe(const auto& failure)
{
  auto line = text(failure.msg()) + ": ";
  std::apply([&line](const auto&... details) { ((line += details + ": "), ...); },
             failure.ctx);
  return line + text(failure.cause);
}

template <class... Failures>
QString text(const std::variant<Failures...>& failures)
{
  return std::visit([](const auto& failure) { return describe(failure); },
                    failures);
}

template <class... Failures>
[[nodiscard]] QString headline(const std::variant<Failures...>& failures)
{
  return std::visit([](const auto& failure) { return text(failure.msg()); },
                    failures);
}

[[nodiscard]] inline auto exits_with(int status)
{
  return [status](const auto& failure) {
    qCritical().noquote() << "power-menu:" << describe(failure);
    return status;
  };
}

}

#endif
