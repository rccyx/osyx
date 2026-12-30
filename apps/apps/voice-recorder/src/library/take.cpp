#include "library/take.hpp"

#include "audio/file.hpp"
#include "audio/meter.hpp"

#include <QList>
#include <QString>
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

double Take::seconds() const
{
  return _meter.seconds();
}

const QList<float>& Take::bars() const
{
  return _meter.bars();
}

audio::Waveform Take::waveform() const
{
  return _meter.waveform();
}

}
