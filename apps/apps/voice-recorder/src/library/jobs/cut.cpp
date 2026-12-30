#include "library/jobs/cut.hpp"

#include "audio/file.hpp"
#include "audio/format.hpp"
#include "audio/meter.hpp"
#include "audio/parts.hpp"

#include <QString>
#include <algorithm>
#include <cstddef>
#include <ryx/result.hpp>
#include <span>

namespace voice {
namespace {

struct Progress
{
  std::size_t done;
  std::size_t total;
};

void _soften(std::span<float> samples, std::size_t done, std::size_t total)
{
  constexpr float FADE = 240;
  for (std::size_t at = 0; at < samples.size(); ++at) {
    const auto edge = std::min(done + at, total - done - at);
    samples[at] *= std::min(1.0F, static_cast<float>(edge) / FADE);
  }
}

ryx::Result<Progress, QString> _advance(Copy& copy, const Progress& at)
{
  constexpr std::size_t CHUNK = 4800;
  audio::Samples samples(std::min(CHUNK, at.total - at.done));
  return copy.reader.read(samples).and_then(
      [&](std::size_t count) -> ryx::Result<Progress, QString> {
        if (count == 0) {
          return ryx::ok(Progress{.done = at.total, .total = at.total});
        }
        const auto heard = std::span(samples).first(count);
        _soften(heard, at.done, at.total);
        return copy.writer.write(heard).transform([&] {
          copy.meter.add(heard);
          return Progress{.done = at.done + count, .total = at.total};
        });
      });
}

ryx::Result<void, QString> _add(Copy& copy, const audio::Part& part)
{
  auto progress = copy.reader.seek(part.start).transform([&] {
    return Progress{.done = 0, .total = copy.reader.samples_in(part.seconds())};
  });
  while (progress && progress->done < progress->total) {
    progress = _advance(copy, *progress);
  }
  return progress.transform([](const Progress&) {});
}

}

ryx::Result<audio::Waveform, QString> copy_parts(Copy& copy,
                                                 const audio::Parts& parts)
{
  ryx::Result<void, QString> written = ryx::ok();
  for (const auto& part : parts) {
    written = written.and_then([&] { return _add(copy, part); });
  }
  return written.and_then([&copy] { return copy.writer.close(); })
      .transform([&copy] { return copy.meter.waveform(); });
}

}
