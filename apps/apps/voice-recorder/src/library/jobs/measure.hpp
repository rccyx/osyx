#ifndef VOICE_LIBRARY_JOBS_MEASURE_HPP
#define VOICE_LIBRARY_JOBS_MEASURE_HPP

#include "audio/meter.hpp"

#include <QString>
#include <atomic>
#include <ryx/result.hpp>

namespace voice {

[[nodiscard]] ryx::Result<audio::Waveform, QString>
measure(const QString& path, const std::atomic_bool& stop);

}

#endif
