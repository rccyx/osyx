#ifndef POWER_JOBS_STATE_HPP
#define POWER_JOBS_STATE_HPP

#include <QByteArray>
#include <QDir>
#include <QJsonObject>
#include <QJsonParseError>
#include <QLockFile>
#include <QString>
#include <memory>
#include <ryx/ryx.hpp>

namespace power::jobs {

using Lock = std::unique_ptr<QLockFile>;

[[nodiscard]] ryx::Result<Lock, QLockFile::LockError>
take_lock(const QDir& directory);
[[nodiscard]] ryx::Result<QByteArray, QString> read_state(const QString& path);
[[nodiscard]] ryx::Result<QJsonObject, QJsonParseError>
parse_state(const QByteArray& bytes);
[[nodiscard]] ryx::Result<void, QString> save_state(const QString& path,
                                                    const QJsonObject& state);

[[nodiscard]] inline auto lock_state(const QDir& directory)
{
  return ryx::run<"StateBusy">([directory] { return take_lock(directory); })
      .msg<"can't lock the saved state">();
}

[[nodiscard]] inline auto load_state(const QString& path)
{
  return ryx::run<"StateUnreadable">([path] { return read_state(path); })
      .msg<"can't read the saved state">()
      .next<"StateInvalid">(parse_state)
      .msg<"the saved state is broken">()
      .ctx(path);
}

}

#endif
