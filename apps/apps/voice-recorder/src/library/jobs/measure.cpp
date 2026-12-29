#include "library/jobs/measure.hpp"

#include "audio/file/reader.hpp"
#include "audio/format.hpp"
#include "audio/meter.hpp"

#include <QString>
#include <atomic>
#include <cstddef>
#include <ryx/result.hpp>
#include <span>

namespace voice {

ryx::Result<audio::Waveform, QString> measure(const QString& path,
                                              const std::atomic_bool& stop)
{
  constexpr std::size_t CHUNK = 4800;
  auto reader = audio::Reader::open(path);
  if (!reader) {
    return ryx::err(reader.error());
  }
  audio::Meter meter(reader->rate());
  audio::Samples samples(CHUNK);
  while (!stop) {
    const auto count = reader->read(samples);
    if (count == 0) {
      break;
    }
    meter.add(std::span(samples).first(count));
  }
  return ryx::ok(meter.waveform());
}

}
