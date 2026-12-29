#include "library/library.hpp"

#include "audio/file/reader.hpp"
#include "audio/file/writer.hpp"
#include "audio/meter.hpp"
#include "audio/parts.hpp"
#include "diagnostic.hpp"
#include "library/folder.hpp"
#include "library/jobs/jobs.hpp"
#include "library/recordings.hpp"
#include "library/take.hpp"

#include <QObject>
#include <QString>
#include <QVariantMap>
#include <optional>
#include <ryx/ryx.hpp>
#include <utility>

namespace voice {

auto Library::_say()
{
  return diagnostic::tells(
      [this](const QString& message) { Q_EMIT said(message); });
}

Library::Library(const Places& places)
    : _folder(places.recordings)
    , _recordings(_folder.recordings())
    , _jobs(_folder)
{
  connect(&_jobs, &Jobs::measured, this, &Library::_measured);
  connect(&_jobs, &Jobs::said, this, &Library::said);
  connect(&_jobs, &Jobs::cut_saved, this,
          [this](const QString& name, const audio::Waveform& waveform) {
            _add(name, waveform);
            Q_EMIT said("Saved as a new recording");
          });
  ryx::run<"CacheFailed">([&] { return _cache.open(places.cache); })
      .msg<"can't open the saved waves">()
      .match([] {}, ryx::on<"CacheFailed">(_say()));
  _load_waveforms();
}

Recordings* Library::recordings()
{
  return &_recordings;
}

QVariantMap Library::open_recording() const
{
  return _recordings.details(_open);
}

ryx::Result<audio::Reader, QString> Library::open_audio() const
{
  return audio::Reader::open(_folder.path(_open));
}

std::optional<Take> Library::new_take()
{
  const auto name = _folder.next_name();
  std::optional<Take> take;
  ryx::run<"FolderFailed">([this] { return _folder.create(); })
      .msg<"can't create the recordings folder">()
      .next<"FileFailed">([this, &name] {
        return audio::Writer::open({.path = _folder.path(name)});
      })
      .msg<"can't create the recording">()
      .match([&](audio::Writer& file) { take.emplace(name, std::move(file)); },
             ryx::on<"FolderFailed">(_say()), ryx::on<"FileFailed">(_say()));
  return take;
}

void Library::save(Take take)
{
  constexpr double SHORTEST = 0.3;
  take.close();
  if (take.waveform().seconds < SHORTEST) {
    _folder.erase(take.name());
    return;
  }
  _add(take.name(), take.waveform());
}

void Library::discard(Take take)
{
  constexpr double WORTH_AN_UNDO = 1;
  take.close();
  if (take.waveform().seconds < WORTH_AN_UNDO) {
    _folder.erase(take.name());
    return;
  }
  static_cast<void>(_trash(take.name()));
}

void Library::save_trimmed(const audio::Parts& parts)
{
  _jobs.cut(
      {.recording = _open, .wanted_name = _open + ", trimmed", .parts = parts});
}

void Library::save_cut(const audio::Parts& parts)
{
  _jobs.cut({.recording = _open, .wanted_name = _open + ", cut", .parts = parts});
}

void Library::choose(int row)
{
  if (_recordings.has(row)) {
    _open = _recordings.at(row).name;
    Q_EMIT open_changed();
  }
}

int Library::open_row() const
{
  return _recordings.row(_open);
}

void Library::rename(int row, const QString& name)
{
  if (!_recordings.has(row)) {
    return;
  }
  ryx::run<"RenameFailed">([&] {
    return _folder.rename({.from = _recordings.at(row).name, .to = name});
  })
      .msg<"can't rename it">()
      .match([&](const QString& after) { _renamed(row, after); },
             ryx::on<"RenameFailed">(_say()));
}

void Library::remove(int row)
{
  if (!_recordings.has(row)) {
    return;
  }
  const auto name = _recordings.at(row).name;
  if (_trash(name)) {
    _cache.forget(name);
    _recordings.remove(row);
  }
}

void Library::undo()
{
  const auto trashed = std::exchange(_trashed, std::nullopt);
  if (!trashed) {
    return;
  }
  ryx::run<"RestoreFailed">([&] { return _folder.restore(*trashed); })
      .msg<"can't bring it back">()
      .match(
          [this](const QString& name) {
            _recordings.add(_folder.recording(name));
            _jobs.measure(name);
          },
          ryx::on<"RestoreFailed">(_say()));
}

void Library::_load_waveforms()
{
  for (int row = 0; row < _recordings.count(); ++row) {
    const auto& recording = _recordings.at(row);
    if (const auto waveform = _cache.waveform(recording)) {
      _recordings.set_waveform(row, *waveform);
    }
    else {
      _jobs.measure(recording.name);
    }
  }
}

void Library::_add(const QString& name, const audio::Waveform& waveform)
{
  auto recording = _folder.recording(name);
  recording.waveform = waveform;
  _cache.save(recording);
  _recordings.add(recording);
}

void Library::_renamed(int row, const QString& name)
{
  const auto before = _recordings.at(row).name;
  _recordings.rename(row, name);
  _cache.forget(before);
  if (_recordings.at(row).waveform.bars.isEmpty()) {
    _jobs.measure(name);
  }
  else {
    _cache.save(_recordings.at(row));
  }
  if (_open == before) {
    _open = name;
    Q_EMIT open_changed();
  }
}

void Library::_measured(const QString& name, const audio::Waveform& waveform)
{
  const auto row = _recordings.row(name);
  if (row < 0) {
    return;
  }
  _recordings.set_waveform(row, waveform);
  _cache.save(_recordings.at(row));
  if (name == _open) {
    Q_EMIT open_changed();
  }
}

bool Library::_trash(const QString& name)
{
  return ryx::run<"TrashFailed">([&] { return _folder.trash(name); })
      .msg<"can't move it to Trash">()
      .match(
          [this](const Trashed& gone) {
            _trashed = gone;
            Q_EMIT trashed("Moved to Trash");
            return true;
          },
          ryx::on<"TrashFailed">([this](const auto& failure) {
            _say()(failure);
            return false;
          }));
}

}
