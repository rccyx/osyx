#ifndef VOICE_LIBRARY_CACHE_CACHE_HPP
#define VOICE_LIBRARY_CACHE_CACHE_HPP

#include "audio/meter.hpp"
#include "library/cache/queries.hpp"
#include "library/recording.hpp"

#include <QByteArray>
#include <QDebug>
#include <QDir>
#include <QFile>
#include <QFileInfo>
#include <QList>
#include <QSqlDatabase>
#include <QSqlQuery>
#include <QString>
#include <QVariantList>
#include <QtLogging>
#include <optional>
#include <ryx/ryx.hpp>

namespace voice {

class Cache final
{
private:
  struct Statement
  {
    QString sql;
    QVariantList values;
  };

  QSqlDatabase _database;
  bool _ready{false};

public:
  Cache() = default;
  ~Cache();
  Cache(const Cache&) = delete;
  Cache& operator=(const Cache&) = delete;
  Cache(Cache&&) = delete;
  Cache& operator=(Cache&&) = delete;

  [[nodiscard]] auto open(const QString& path)
  {
    return ryx::run<"CacheFailed">([this, path]() -> ryx::Result<void, QString> {
             if (!QFileInfo(path).dir().mkpath(".")) {
               return ryx::err(qt_error_string());
             }
             return _connect(path)
                 .or_else([this, &path](const QString& cause) {
                   qWarning().noquote()
                       << "voice-recorder: starting the saved waves over:"
                       << cause;
                   _close();
                   QFile::remove(path);
                   return _connect(path);
                 })
                 .transform([this] { _ready = true; });
           })
        .msg<"can't open the saved waves">()
        .ctx(path);
  }

  [[nodiscard]] auto waveform(const Recording& recording) const
  {
    using Found = std::optional<audio::Waveform>;
    return ryx::run<"WaveUnread">(
               [this, recording]() -> ryx::Result<Found, QString> {
                 if (!_ready) {
                   return ryx::ok(Found{});
                 }
                 return _run(_find(recording)).transform([](QSqlQuery query) {
                   return _stored(query);
                 });
               })
        .msg<"can't read the saved wave">()
        .ctx(recording.name);
  }

  [[nodiscard]] auto save(const Recording& recording) const
  {
    return ryx::run<"WaveUnsaved">([this,
                                    recording]() -> ryx::Result<void, QString> {
             if (!_ready) {
               return ryx::ok();
             }
             return _run({
                             .sql = queries::SAVE,
                             .values = {recording.name,
                                        recording.changed.toMSecsSinceEpoch(),
                                        recording.size, recording.waveform.seconds,
                                        _bytes(recording.waveform.bars)}
             })
                 .transform([](const QSqlQuery&) {});
           })
        .msg<"can't save the wave">()
        .ctx(recording.name);
  }

  [[nodiscard]] auto forget(const QString& name) const
  {
    return ryx::run<"WaveUnforgotten">(
               [this, name]() -> ryx::Result<void, QString> {
                 if (!_ready) {
                   return ryx::ok();
                 }
                 return _run({.sql = queries::FORGET, .values = {name}})
                     .transform([](const QSqlQuery&) {});
               })
        .msg<"can't forget the saved wave">()
        .ctx(name);
  }

private:
  [[nodiscard]] ryx::Result<void, QString> _connect(const QString& path);
  void _close();
  [[nodiscard]] ryx::Result<QSqlQuery, QString>
  _run(const Statement& statement) const;
  [[nodiscard]] static Statement _find(const Recording& recording);
  [[nodiscard]] static std::optional<audio::Waveform> _stored(QSqlQuery& query);
  [[nodiscard]] static QByteArray _bytes(const QList<float>& bars);
};

}

#endif
