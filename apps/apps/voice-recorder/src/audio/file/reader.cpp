#include "audio/file/reader.hpp"

#include "audio/file/handle.hpp"

#include <QFile>
#include <QString>
#include <algorithm>
#include <cstddef>
#include <numeric>
#include <ryx/result.hpp>
#include <sndfile.h>
#include <span>
#include <utility>

namespace voice::audio {

Reader::Reader(Handle file, const Shape& shape)
    : _file(std::move(file))
    , _shape(shape)
{
}

ryx::Result<Reader, QString> Reader::open(const QString& path)
{
  SF_INFO info{};
  Handle file(sf_open(QFile::encodeName(path).constData(), SFM_READ, &info));
  if (!file) {
    return ryx::err(QString::fromUtf8(sf_strerror(nullptr)));
  }
  return ryx::ok(
      Reader(std::move(file), {.rate = info.samplerate,
                               .channels = static_cast<std::size_t>(info.channels),
                               .frames = info.frames}));
}

int Reader::rate() const
{
  return _shape.rate;
}

double Reader::seconds() const
{
  return static_cast<double>(_shape.frames) / _shape.rate;
}

void Reader::seek(double seconds)
{
  const auto frame = static_cast<sf_count_t>(seconds * _shape.rate);
  sf_seek(_file.get(), std::clamp<sf_count_t>(frame, 0, _shape.frames),
          SF_SEEK_SET);
}

std::size_t Reader::read(std::span<float> samples)
{
  const auto channels = _shape.channels;
  _frames.resize(samples.size() * channels);
  const auto count = sf_readf_float(_file.get(), _frames.data(),
                                    static_cast<sf_count_t>(samples.size()));
  const auto read = static_cast<std::size_t>(std::max<sf_count_t>(0, count));
  for (std::size_t at = 0; at < read; ++at) {
    const auto frame = std::span(_frames).subspan(at * channels, channels);
    samples[at] = std::accumulate(frame.begin(), frame.end(), 0.0F) /
                  static_cast<float>(channels);
  }
  return read;
}

}
