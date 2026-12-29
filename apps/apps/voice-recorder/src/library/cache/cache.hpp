#ifndef VOICE_LIBRARY_CACHE_CACHE_HPP
#define VOICE_LIBRARY_CACHE_CACHE_HPP

#include "audio/meter.hpp"
#include "library/cache/database.hpp"
#include "library/recording.hpp"

#include <QString>
#include <optional>
#include <ryx/result.hpp>

namespace voice {

class Cache final
{
private:
  Database _database;
  bool _ready{false};

public:
  [[nodiscard]] ryx::Result<void, QString> open(const QString& path);
  [[nodiscard]] std::optional<audio::Waveform>
  waveform(const Recording& recording) const;
  void save(const Recording& recording) const;
  void forget(const QString& name) const;

private:
  [[nodiscard]] ryx::Result<void, QString> _connect(const QString& path);
  void _write(const Database::Statement& statement) const;
};

}

#endif
