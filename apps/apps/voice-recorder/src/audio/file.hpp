#ifndef VOICE_AUDIO_FILE_HPP
#define VOICE_AUDIO_FILE_HPP

#include "audio/format.hpp"

#include <QString>
#include <QtTypes>
#include <cstddef>
#include <memory>
#include <ryx/result.hpp>
#include <sndfile.h>
#include <span>

namespace voice::audio {

struct Close
{
  void operator()(SNDFILE* file) const;
};

using Handle = std::unique_ptr<SNDFILE, Close>;

class Reader final
{
private:
  struct Shape
  {
    int rate;
    std::size_t channels;
    qint64 frames;
  };

  Handle _file;
  Shape _shape;
  Samples _frames;

  Reader(Handle file, const Shape& shape);

public:
  [[nodiscard]] static ryx::Result<Reader, QString> open(const QString& path);

  [[nodiscard]] int rate() const;
  [[nodiscard]] double seconds() const;
  [[nodiscard]] std::size_t samples_in(double seconds) const;
  [[nodiscard]] ryx::Result<void, QString> seek(double seconds);
  [[nodiscard]] ryx::Result<std::size_t, QString> read(std::span<float> samples);
};

struct Target
{
  QString path;
  int rate{RATE};
};

class Writer final
{
private:
  Handle _file;

  explicit Writer(Handle file);

public:
  [[nodiscard]] static ryx::Result<Writer, QString> open(const Target& target);

  [[nodiscard]] ryx::Result<void, QString> write(std::span<const float> samples);
  [[nodiscard]] ryx::Result<void, QString> close();
};

}

#endif
