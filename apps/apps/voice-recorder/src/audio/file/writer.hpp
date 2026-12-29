#ifndef VOICE_AUDIO_FILE_WRITER_HPP
#define VOICE_AUDIO_FILE_WRITER_HPP

#include "audio/file/handle.hpp"
#include "audio/format.hpp"

#include <QString>
#include <ryx/result.hpp>
#include <span>

namespace voice::audio {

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
  void close();
};

}

#endif
