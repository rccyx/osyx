#include "library/take.hpp"

#include "audio/file/writer.hpp"
#include "audio/format.hpp"
#include "audio/meter.hpp"

#include <QString>
#include <ryx/result.hpp>
#include <utility>

namespace voice {

Take::Take(QString name, audio::Writer file)
    : _name(std::move(name))
    , _file(std::move(file))
{
}

const QString& Take::name() const
{
  return _name;
}

audio::Waveform Take::waveform() const
{
  return _meter.waveform();
}

ryx::Result<void, QString> Take::add(const audio::Samples& samples)
{
  auto written = _file.write(samples);
  if (written) {
    _meter.add(samples);
  }
  return written;
}

void Take::close()
{
  _file.close();
}

}
