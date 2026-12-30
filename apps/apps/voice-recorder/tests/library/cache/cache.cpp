#include "library/cache/cache.hpp"

#include "harness/check.hpp"
#include "library/recording.hpp"

#include <QCoreApplication>
#include <QDateTime>
#include <QFile>
#include <QIODevice>
#include <QString>
#include <QTemporaryDir>
#include <optional>
#include <ryx/ryx.hpp>

namespace {

voice::Recording _recording()
{
  return {
      .name = "Zoë's idea",
      .changed = QDateTime::fromMSecsSinceEpoch(1'767'000'000'123),
      .size = 48'213,
      .waveform = {.seconds = 12.5, .bars = {0.25F, 0.75F}}
  };
}

void remembers_the_wave_of_an_unchanged_recording()
{
  const QTemporaryDir folder;
  voice::Cache cache;
  const ryx::Result opened = cache.open(folder.filePath("recordings.db"));
  check(opened.has_value());
  const ryx::Result saved = cache.save(_recording());
  check(saved.has_value());
  const ryx::Result found = cache.waveform(_recording());
  check(found.has_value());
  const auto wave = found.value_or(std::nullopt);
  check(wave && wave->bars == _recording().waveform.bars);
}

void forgets_the_wave_when_the_file_changed()
{
  const QTemporaryDir folder;
  voice::Cache cache;
  const ryx::Result opened = cache.open(folder.filePath("recordings.db"));
  check(opened.has_value());
  const ryx::Result saved = cache.save(_recording());
  check(saved.has_value());
  auto changed = _recording();
  changed.size += 1;
  const ryx::Result found = cache.waveform(changed);
  check(found && !*found);
}

void starts_over_when_the_database_is_broken()
{
  const QTemporaryDir folder;
  const auto path = folder.filePath("recordings.db");
  {
    QFile file(path);
    check(file.open(QIODevice::WriteOnly));
    check(file.write("this was never a database, not even close") > 0);
  }
  voice::Cache cache;
  const ryx::Result opened = cache.open(path);
  check(opened.has_value());
}

}

int main(int argc, char** argv)
{
  const QCoreApplication app(argc, argv);
  remembers_the_wave_of_an_unchanged_recording();
  forgets_the_wave_when_the_file_changed();
  starts_over_when_the_database_is_broken();
}
