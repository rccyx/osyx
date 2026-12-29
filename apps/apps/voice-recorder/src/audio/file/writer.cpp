#include "audio/file/writer.hpp"

#include "audio/file/handle.hpp"

#include <QFile>
#include <QString>
#include <ryx/result.hpp>
#include <sndfile.h>
#include <span>
#include <utility>

namespace voice::audio {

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

void Writer::close()
{
  _file.reset();
}

}
