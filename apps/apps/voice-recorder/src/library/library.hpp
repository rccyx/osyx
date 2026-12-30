#ifndef VOICE_LIBRARY_LIBRARY_HPP
#define VOICE_LIBRARY_LIBRARY_HPP

#include "audio/file.hpp"
#include "audio/meter.hpp"
#include "audio/parts.hpp"
#include "library/cache/cache.hpp"
#include "library/folder.hpp"
#include "library/jobs/jobs.hpp"
#include "library/recording.hpp"
#include "library/recordings.hpp"
#include "library/take.hpp"

#include <QDir>
#include <QObject>
#include <QString>
#include <QVariantMap>
#include <optional>
#include <ryx/ryx.hpp>
#include <utility>

namespace voice {

class Library final : public QObject
{
  Q_OBJECT
  Q_PROPERTY(voice::Recordings* recordings READ recordings CONSTANT)
  Q_PROPERTY(QVariantMap open READ open_recording NOTIFY open_changed)
private:
  Folder _folder;
  Cache _cache;
  Recordings _recordings;
  Jobs _jobs;
  QString _open;
  std::optional<Trashed> _trashed;

public:
  struct Places
  {
    QDir recordings;
    QString cache;
  };

  explicit Library(const Places& places);

  [[nodiscard]] Recordings* recordings();
  [[nodiscard]] QVariantMap open_recording() const;

  [[nodiscard]] auto open_audio() const
  {
    const auto path = _folder.path(_open);
    return ryx::run<"OpenFailed">([path] { return audio::Reader::open(path); })
        .msg<"can't open it">()
        .ctx(path);
  }

  [[nodiscard]] auto new_take() const
  {
    const auto name = _folder.next_name();
    return _folder.create()
        .next<"TakeFailed">([name, path = _folder.path(name)] {
          return audio::Writer::open({.path = path})
              .transform([&name](audio::Writer file) {
                return Take(name, std::move(file));
              });
        })
        .msg<"can't create the recording">();
  }

  void save(Take take);
  void discard(Take take);
  void save_trimmed(const audio::Parts& parts);
  void save_cut(const audio::Parts& parts);

  Q_INVOKABLE void choose(int row);
  Q_INVOKABLE [[nodiscard]] int open_row() const;
  Q_INVOKABLE void rename(int row, const QString& name);
  Q_INVOKABLE void remove(int row);
  Q_INVOKABLE void undo();

Q_SIGNALS:
  void open_changed();
  void said(const QString& message);
  void trashed(const QString& message);

private:
  void _load_waveforms();
  void _load_waveform(int row);
  void _add(const QString& name, const audio::Waveform& waveform);
  void _renamed(int row, const QString& name);
  void _measured(const QString& name, const audio::Waveform& waveform);
  void _trash(const QString& name);
  void _close(Take& take);
  void _remember(const Recording& recording) const;
  void _forget(const QString& name) const;
  void _erase(const QString& name) const;
};

}

#endif
