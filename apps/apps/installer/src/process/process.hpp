#ifndef OSYX_PROCESS_HPP
#define OSYX_PROCESS_HPP

#include <QProcess>
#include <QProcessEnvironment>
#include <QString>
#include <QStringList>
#include <cstdint>
#include <expected>
#include <functional>

namespace osyx::process {

enum class Fault : std::uint8_t
{
  not_started,
  crashed,
  refused,
};

struct ExitError
{
  Fault fault;
  int code = 0;
  QString reason;
};

struct Command
{
  QString program;
  QStringList arguments;
  QProcessEnvironment environment;
};

using Report = std::function<void(const QStringList&)>;

[[nodiscard]] std::expected<void, ExitError> outcome(const QProcess& process);

[[nodiscard]] std::expected<void, ExitError> stream(const Command& command,
                                                    const Report& report);

}

#endif
