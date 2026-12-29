#include "library/cache/cache.hpp"

#include "audio/meter.hpp"
#include "library/cache/database.hpp"
#include "library/cache/queries.hpp"
#include "library/recording.hpp"

#include <QByteArray>
#include <QDebug>
#include <QDir>
#include <QFile>
#include <QFileInfo>
#include <QList>
#include <QString>
#include <QtLogging>
#include <QtTypes>
#include <cstring>
#include <optional>
#include <ryx/result.hpp>

namespace voice {
namespace {

QByteArray _bytes(const QList<float>& bars)
{
  QByteArray bytes(bars.size() * qsizetype{sizeof(float)}, '\0');
  std::memcpy(bytes.data(), bars.constData(),
              static_cast<std::size_t>(bytes.size()));
  return bytes;
}

QList<float> _bars(const QByteArray& bytes)
{
  QList<float> bars(bytes.size() / qsizetype{sizeof(float)});
  std::memcpy(bars.data(), bytes.constData(),
              static_cast<std::size_t>(bars.size()) * sizeof(float));
  return bars;
}

Database::Statement _find(const Recording& recording)
{
  return {
      .sql = queries::FIND,
      .values = {recording.name, recording.changed.toMSecsSinceEpoch(),
                 recording.size}
  };
}

}

ryx::Result<void, QString> Cache::open(const QString& path)
{
  if (!QFileInfo(path).dir().mkpath(".")) {
    return ryx::err(path);
  }
  auto connected = _connect(path);
  if (!connected) {
    _database.close();
    QFile::remove(path);
    connected = _connect(path);
  }
  _ready = connected.has_value();
  return connected;
}

std::optional<audio::Waveform> Cache::waveform(const Recording& recording) const
{
  if (!_ready) {
    return std::nullopt;
  }
  auto found = _database.run(_find(recording));
  if (!found || !found->next()) {
    return std::nullopt;
  }
  return audio::Waveform{.seconds = found->value("seconds").toDouble(),
                         .bars = _bars(found->value("wave").toByteArray())};
}

void Cache::save(const Recording& recording) const
{
  _write({
      .sql = queries::SAVE,
      .values = {recording.name, recording.changed.toMSecsSinceEpoch(),
                 recording.size, recording.waveform.seconds,
                 _bytes(recording.waveform.bars)}
  });
}

void Cache::forget(const QString& name) const
{
  _write({.sql = queries::FORGET, .values = {name}});
}

ryx::Result<void, QString> Cache::_connect(const QString& path)
{
  const auto works = [this](const Database::Statement& statement) {
    return _database.run(statement).transform([](const auto&) {});
  };
  return _database.open(path)
      .and_then([&] { return works({.sql = queries::CREATE, .values = {}}); })
      .and_then([&] { return works(_find({})); });
}

void Cache::_write(const Database::Statement& statement) const
{
  if (!_ready) {
    return;
  }
  if (const auto written = _database.run(statement); !written) {
    qWarning().noquote() << "voice-recorder: can't save the wave:"
                         << written.error();
  }
}

}
