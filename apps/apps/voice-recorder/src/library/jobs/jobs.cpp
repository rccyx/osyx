#include "library/jobs/jobs.hpp"

#include "audio/file.hpp"
#include "audio/format.hpp"
#include "audio/meter.hpp"
#include "diagnostic.hpp"
#include "library/folder.hpp"
#include "library/jobs/cut.hpp"

#include <QFile>
#include <QObject>
#include <QString>
#include <atomic>
#include <cstddef>
#include <ryx/ryx.hpp>
#include <span>
#include <utility>

namespace voice {
namespace {

ryx::Result<audio::Waveform, QString> _waveform(audio::Reader& file,
                                                const std::atomic_bool& stop)
{
  constexpr std::size_t CHUNK = 4800;
  audio::Meter meter(file.rate());
  audio::Samples samples(CHUNK);
  auto count = file.read(samples);
  while (count && *count > 0 && !stop) {
    meter.add(std::span(samples).first(*count));
    count = file.read(samples);
  }
  return count.transform([&](std::size_t) { return meter.waveform(); });
}

auto _open_and_measure(const QString& path, const std::atomic_bool& stop)
{
  return ryx::run<"MeasureFailed">([path, &stop] {
           return audio::Reader::open(path).and_then(
               [&stop](audio::Reader file) { return _waveform(file, stop); });
         })
      .msg<"can't measure the recording">()
      .ctx(path);
}

}

Jobs::Jobs(Folder folder)
    : _folder(std::move(folder))
{
  _cutting.setMaxThreadCount(1);
}

Jobs::~Jobs()
{
  _stop = true;
  _measuring.waitForDone();
  _cutting.waitForDone();
}

void Jobs::measure(const QString& name)
{
  _measuring.start([this, name] { _measure(name); });
}

void Jobs::cut(const Edit& edit)
{
  _cutting.start([this, edit] { _cut(edit); });
}

void Jobs::_measure(const QString& name)
{
  _open_and_measure(_folder.path(name), _stop)
      .match(
          [this, &name](const audio::Waveform& waveform) {
            if (!_stop) {
              Q_EMIT measured(name, waveform);
            }
          },
          ryx::on<"MeasureFailed">(diagnostic::warns()));
}

void Jobs::_cut(const Edit& edit)
{
  const auto draft = _folder.draft(_folder.free_name(edit.wanted_name));
  const auto drops = [this, &draft](const auto& failure) {
    diagnostic::report(failure);
    QFile::remove(draft);
    Q_EMIT said("can't save the edit");
  };
  voice::cut(
      {.from = _folder.path(edit.recording), .to = draft, .parts = edit.parts})
      .next<"DraftUnmoved">(
          [this, &draft,
           &edit](const audio::Waveform& waveform) -> ryx::Result<Saved, QString> {
            const auto name = _folder.free_name(edit.wanted_name);
            QFile file(draft);
            if (!file.rename(_folder.path(name))) {
              return ryx::err(file.errorString());
            }
            return ryx::ok(Saved{.name = name, .waveform = waveform});
          })
      .msg<"can't move the edit into place">()
      .match(
          [this](const Saved& saved) {
            Q_EMIT cut_saved(saved.name, saved.waveform);
          },
          ryx::on<"SourceUnreadable">(drops), ryx::on<"DraftUnavailable">(drops),
          ryx::on<"DraftUnwritten">(drops), ryx::on<"DraftUnmoved">(drops));
}

}
