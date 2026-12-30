#include "audio/file.hpp"

#include <QFile>
#include <QString>
#include <algorithm>
#include <cmath>
#include <cstddef>
#include <numeric>
#include <ryx/result.hpp>
#include <sndfile.h>
#include <span>
#include <utility>

namespace voice::audio {

void Close::operator()(SNDFILE* file) const
{
  sf_close(file);
}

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

std::size_t Reader::samples_in(double seconds) const
{
  return static_cast<std::size_t>(std::llround(seconds * _shape.rate));
}

ryx::Result<void, QString> Reader::seek(double seconds)
{
  const auto frame = static_cast<sf_count_t>(seconds * _shape.rate);
  const auto wanted = std::clamp<sf_count_t>(frame, 0, _shape.frames);
  if (sf_seek(_file.get(), wanted, SF_SEEK_SET) < 0) {
    return ryx::err(QString::fromUtf8(sf_strerror(_file.get())));
  }
  return ryx::ok();
}

ryx::Result<std::size_t, QString> Reader::read(std::span<float> samples)
{
  const auto channels = _shape.channels;
  _frames.resize(samples.size() * channels);
  const auto count = sf_readf_float(_file.get(), _frames.data(),
                                    static_cast<sf_count_t>(samples.size()));
  if (sf_error(_file.get()) != SF_ERR_NO_ERROR) {
    return ryx::err(QString::fromUtf8(sf_strerror(_file.get())));
  }
  const auto read = static_cast<std::size_t>(count);
  for (std::size_t at = 0; at < read; ++at) {
    const auto frame = std::span(_frames).subspan(at * channels, channels);
    samples[at] = std::accumulate(frame.begin(), frame.end(), 0.0F) /
                  static_cast<float>(channels);
  }
  return ryx::ok(read);
}

Writer::Writer(Handle file)
    : _file(std::move(file))
{
}

ryx::Result<Writer, QString> Writer::open(const Target& target)
{
  SF_INFO info{};
  info.samplerate = target.rate;
  info.channels = 1;
  info.format = SF_FORMAT_OGG | SF_FORMAT_OPUS;
  Handle file(
      sf_open(QFile::encodeName(target.path).constData(), SFM_WRITE, &info));
  if (!file) {
    return ryx::err(QString::fromUtf8(sf_strerror(nullptr)));
  }
  double latency = 200;
  sf_command(file.get(), SFC_SET_OGG_PAGE_LATENCY_MS, &latency, sizeof(latency));
  return ryx::ok(Writer(std::move(file)));
}

ryx::Result<void, QString> Writer::write(std::span<const float> samples)
{
  const auto count = static_cast<sf_count_t>(samples.size());
  if (sf_writef_float(_file.get(), samples.data(), count) != count) {
    return ryx::err(QString::fromUtf8(sf_strerror(_file.get())));
  }
  return ryx::ok();
}

ryx::Result<void, QString> Writer::close()
{
  if (const auto status = sf_close(_file.release()); status != 0) {
    return ryx::err(QString::fromUtf8(sf_error_number(status)));
  }
  return ryx::ok();
}

}
