#include "library/jobs/cut.hpp"

#include "audio/file/reader.hpp"
#include "audio/file/writer.hpp"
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

struct Copy
{
  audio::Reader* reader;
  audio::Writer* writer;
  audio::Meter* meter;
};

void _soften(std::span<float> samples, std::size_t done, std::size_t total)
{
  constexpr float FADE = 240;
  for (std::size_t at = 0; at < samples.size(); ++at) {
    const auto edge = std::min(done + at, total - done - at);
    samples[at] *= std::min(1.0F, static_cast<float>(edge) / FADE);
  }
}

ryx::Result<void, QString> _copy(const Copy& copy, const audio::Part& part)
{
  constexpr std::size_t CHUNK = 4800;
  const auto total =
      audio::samples_in({.seconds = part.seconds(), .rate = copy.reader->rate()});
  audio::Samples samples(CHUNK);
  copy.reader->seek(part.start);
  std::size_t done = 0;
  while (done < total) {
    const auto wanted = std::min(CHUNK, total - done);
    const auto count = copy.reader->read(std::span(samples).first(wanted));
    if (count == 0) {
      break;
    }
    const auto heard = std::span(samples).first(count);
    _soften(heard, done, total);
    copy.meter->add(heard);
    if (const auto written = copy.writer->write(heard); !written) {
      return written;
    }
    done += count;
  }
  return ryx::ok();
}

}

ryx::Result<audio::Waveform, QString> cut(const Cut& cut)
{
  auto reader = audio::Reader::open(cut.from);
  if (!reader) {
    return ryx::err(reader.error());
  }
  auto writer = audio::Writer::open({.path = cut.to, .rate = reader->rate()});
  if (!writer) {
    return ryx::err(writer.error());
  }
  audio::Meter meter(reader->rate());
  for (const auto& part : cut.parts) {
    const auto copied =
        _copy({.reader = &*reader, .writer = &*writer, .meter = &meter}, part);
    if (!copied) {
      return ryx::err(copied.error());
    }
  }
  return ryx::ok(meter.waveform());
}

}
