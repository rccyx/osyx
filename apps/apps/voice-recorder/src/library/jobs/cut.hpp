#ifndef VOICE_LIBRARY_JOBS_CUT_HPP
#define VOICE_LIBRARY_JOBS_CUT_HPP

#include "audio/file.hpp"
#include "audio/meter.hpp"
#include "audio/parts.hpp"

#include <QString>
#include <ryx/ryx.hpp>
#include <utility>

namespace voice {

struct Cut
{
  QString from;
  QString to;
  audio::Parts parts;
};

struct Copy
{
  audio::Meter meter;
  audio::Reader reader;
  audio::Writer writer;
};

[[nodiscard]] ryx::Result<audio::Waveform, QString>
copy_parts(Copy& copy, const audio::Parts& parts);

[[nodiscard]] inline auto cut(const Cut& cut)
{
  return ryx::run<"SourceUnreadable">(
             [from = cut.from] { return audio::Reader::open(from); })
      .msg<"can't open the recording">()
      .next<"DraftUnavailable">([to = cut.to](audio::Reader& reader) {
        return audio::Writer::open({.path = to, .rate = reader.rate()})
            .transform([&reader](audio::Writer writer) {
              return Copy{.meter = audio::Meter(reader.rate()),
                          .reader = std::move(reader),
                          .writer = std::move(writer)};
            });
      })
      .msg<"can't create the edit">()
      .next<"DraftUnwritten">(
          [parts = cut.parts](Copy& copy) { return copy_parts(copy, parts); })
      .msg<"can't write the edit">()
      .ctx(cut.from);
}

}

#endif
