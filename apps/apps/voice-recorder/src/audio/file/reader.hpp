#ifndef VOICE_AUDIO_FILE_READER_HPP
#define VOICE_AUDIO_FILE_READER_HPP

#include "audio/file/handle.hpp"
#include "audio/format.hpp"

#include <QString>
#include <QtTypes>
#include <cstddef>
#include <ryx/result.hpp>
#include <span>

namespace voice::audio {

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
  void seek(double seconds);
  [[nodiscard]] std::size_t read(std::span<float> samples);
};

}

#endif
