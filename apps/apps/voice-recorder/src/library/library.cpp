#include "library/library.hpp"

#include "audio/meter.hpp"
#include "audio/parts.hpp"
#include "diagnostic.hpp"
#include "library/folder.hpp"
#include "library/jobs/jobs.hpp"
#include "library/recording.hpp"
#include "library/recordings.hpp"
#include "library/take.hpp"

#include <QObject>
#include <QString>
#include <QVariantMap>
#include <optional>
#include <ryx/ryx.hpp>
#include <utility>

namespace voice {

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
  _cache.open(places.cache)
      .match([] {}, ryx::on<"CacheFailed">(diagnostic::told_by(*this)));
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

void Library::save(Take take)
{
  constexpr double SHORTEST = 0.3;
  _close(take);
  if (take.seconds() < SHORTEST) {
    _erase(take.name());
    return;
  }
  _add(take.name(), take.waveform());
}

void Library::discard(Take take)
{
  constexpr double WORTH_AN_UNDO = 1;
  _close(take);
  if (take.seconds() < WORTH_AN_UNDO) {
    _erase(take.name());
    return;
  }
  _trash(take.name());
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
  return _recordings.row(_open).value_or(-1);
}

void Library::rename(int row, const QString& name)
{
  if (!_recordings.has(row)) {
    return;
  }
  _folder.rename({.from = _recordings.at(row).name, .to = name})
      .match([&](const QString& after) { _renamed(row, after); },
             ryx::on<"RenameFailed">(diagnostic::told_by(*this)));
}

void Library::remove(int row)
{
  if (_recordings.has(row)) {
    _trash(_recordings.at(row).name);
  }
}

void Library::undo()
{
  const auto trashed = std::exchange(_trashed, std::nullopt);
  if (!trashed) {
    return;
  }
  _folder.restore(*trashed).match(
      [this](const QString& name) {
        _recordings.add(_folder.recording(name));
        _jobs.measure(name);
      },
      ryx::on<"RestoreFailed">(diagnostic::told_by(*this)));
}

void Library::_load_waveforms()
{
  for (int row = 0; row < _recordings.count(); ++row) {
    _load_waveform(row);
  }
}

void Library::_load_waveform(int row)
{
  const auto& recording = _recordings.at(row);
  _cache.waveform(recording).match(
      [&](const std::optional<audio::Waveform>& found) {
        if (found) {
          _recordings.set_waveform(row, *found);
        }
        else {
          _jobs.measure(recording.name);
        }
      },
      ryx::on<"WaveUnread">([&](const auto& failure) {
        diagnostic::warn(failure);
        _jobs.measure(recording.name);
      }));
}

void Library::_add(const QString& name, const audio::Waveform& waveform)
{
  auto recording = _folder.recording(name);
  recording.waveform = waveform;
  _remember(recording);
  _recordings.add(recording);
}

void Library::_renamed(int row, const QString& name)
{
  const auto before = _recordings.at(row).name;
  _recordings.rename(row, name);
  _forget(before);
  if (_recordings.at(row).waveform.bars.isEmpty()) {
    _jobs.measure(name);
  }
  else {
    _remember(_recordings.at(row));
  }
  if (_open == before) {
    _open = name;
    Q_EMIT open_changed();
  }
}

void Library::_measured(const QString& name, const audio::Waveform& waveform)
{
  const auto row = _recordings.row(name);
  if (!row) {
    return;
  }
  _recordings.set_waveform(*row, waveform);
  _remember(_recordings.at(*row));
  if (name == _open) {
    Q_EMIT open_changed();
  }
}

void Library::_trash(const QString& name)
{
  _folder.trash(name).match(
      [this](const Trashed& gone) {
        _trashed = gone;
        Q_EMIT trashed("Moved to Trash");
        _forget(gone.name);
        if (const auto row = _recordings.row(gone.name)) {
          _recordings.remove(*row);
        }
      },
      ryx::on<"TrashFailed">(diagnostic::told_by(*this)));
}

void Library::_close(Take& take)
{
  take.close().match([] {}, ryx::on<"TakeUnfinished">(diagnostic::told_by(*this)));
}

void Library::_remember(const Recording& recording) const
{
  _cache.save(recording).match([] {}, ryx::on<"WaveUnsaved">(diagnostic::warns()));
}

void Library::_forget(const QString& name) const
{
  _cache.forget(name).match([] {},
                            ryx::on<"WaveUnforgotten">(diagnostic::warns()));
}

void Library::_erase(const QString& name) const
{
  _folder.erase(name).match([] {}, ryx::on<"EraseFailed">(diagnostic::warns()));
}

}
