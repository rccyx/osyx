#include "library/jobs/jobs.hpp"

#include "audio/meter.hpp"
#include "diagnostic.hpp"
#include "library/folder.hpp"
#include "library/jobs/cut.hpp"
#include "library/jobs/measure.hpp"

#include <QFile>
#include <QObject>
#include <QString>
#include <ryx/ryx.hpp>

namespace voice {

Jobs::Jobs(const Folder& folder)
    : _folder(folder)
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
  _measuring.start([this, name] {
    const auto waveform = voice::measure(_folder.path(name), _stop);
    if (waveform && !_stop) {
      Q_EMIT measured(name, *waveform);
    }
  });
}

void Jobs::cut(const Edit& edit)
{
  _cutting.start([this, edit] {
    ryx::run<"CutFailed">([&] { return _save(edit); })
        .msg<"can't save the edit">()
        .match(
            [this](const Saved& saved) {
              Q_EMIT cut_saved(saved.name, saved.waveform);
            },
            ryx::on<"CutFailed">(diagnostic::tells(
                [this](const QString& message) { Q_EMIT said(message); })));
  });
}

ryx::Result<Jobs::Saved, QString> Jobs::_save(const Edit& edit) const
{
  const auto draft = _folder.draft(_folder.free_name(edit.wanted_name));
  const auto waveform = voice::cut(
      {.from = _folder.path(edit.recording), .to = draft, .parts = edit.parts});
  if (!waveform) {
    QFile::remove(draft);
    return ryx::err(waveform.error());
  }
  const auto name = _folder.free_name(edit.wanted_name);
  QFile file(draft);
  if (!file.rename(_folder.path(name))) {
    return ryx::err(file.errorString());
  }
  return ryx::ok(Saved{.name = name, .waveform = *waveform});
}

}
