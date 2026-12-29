#include "library/cache/cache.hpp"

#include "harness/check.hpp"
#include "library/recording.hpp"

#include <QCoreApplication>
#include <QDateTime>
#include <QFile>
#include <QIODevice>
#include <QString>
#include <QTemporaryDir>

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
  check(cache.open(folder.filePath("recordings.db")).has_value());
  cache.save(_recording());
  const auto waveform = cache.waveform(_recording());
  check(waveform.has_value());
  check(waveform->bars == _recording().waveform.bars);
}

void forgets_the_wave_when_the_file_changed()
{
  const QTemporaryDir folder;
  voice::Cache cache;
  check(cache.open(folder.filePath("recordings.db")).has_value());
  cache.save(_recording());
  auto changed = _recording();
  changed.size += 1;
  check(!cache.waveform(changed));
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
  check(cache.open(path).has_value());
}

}

int main(int argc, char** argv)
{
  const QCoreApplication app(argc, argv);
  remembers_the_wave_of_an_unchanged_recording();
  forgets_the_wave_when_the_file_changed();
  starts_over_when_the_database_is_broken();
}
