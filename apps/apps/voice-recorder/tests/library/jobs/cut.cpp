#include "library/jobs/cut.hpp"

#include "audio/file.hpp"
#include "audio/format.hpp"
#include "harness/check.hpp"

#include <QString>
#include <QTemporaryDir>
#include <cmath>
#include <cstddef>
#include <ryx/ryx.hpp>

namespace {

using voice::audio::RATE;
using voice::audio::Samples;

void _record(const QString& path, int seconds)
{
  auto file = voice::audio::Writer::open({.path = path});
  check(file.has_value());
  const Samples samples(static_cast<std::size_t>(seconds * RATE), 0.1F);
  check(file->write(samples).has_value());
  check(file->close().has_value());
}

void saves_only_the_given_parts()
{
  const QTemporaryDir folder;
  const auto from = folder.filePath("Call with Zoë.opus");
  _record(from, 5);
  const ryx::Result saved = voice::cut({
      .from = from,
      .to = folder.filePath("Call with Zoë, cut.opus"),
      .parts = {{.start = 0, .end = 1}, {.start = 3, .end = 5}}
  });
  check(saved.has_value());
  check(std::abs(saved->seconds - 3) < 0.01);
}

void names_a_missing_recording_as_the_failed_step()
{
  const QTemporaryDir folder;
  const auto unreadable =
      voice::cut({.from = folder.filePath("Never recorded.opus"),
                  .to = folder.filePath("Never recorded, cut.opus"),
                  .parts = {{.start = 0, .end = 1}}})
          .match([](const auto&) { return false; },
                 ryx::on<"SourceUnreadable">([](const auto&) { return true; }),
                 ryx::on<"DraftUnavailable">([](const auto&) { return false; }),
                 ryx::on<"DraftUnwritten">([](const auto&) { return false; }));
  check(unreadable);
}

}

int main()
{
  saves_only_the_given_parts();
  names_a_missing_recording_as_the_failed_step();
}
