#ifndef VOICE_LIBRARY_JOBS_CUT_HPP
#define VOICE_LIBRARY_JOBS_CUT_HPP

#include "audio/meter.hpp"
#include "audio/parts.hpp"

#include <QString>
#include <ryx/result.hpp>

namespace voice {

struct Cut
{
  QString from;
  QString to;
  audio::Parts parts;
};

[[nodiscard]] ryx::Result<audio::Waveform, QString> cut(const Cut& cut);

}

#endif
