#ifndef VOICE_AUDIO_FILE_HANDLE_HPP
#define VOICE_AUDIO_FILE_HANDLE_HPP

#include <memory>
#include <sndfile.h>

namespace voice::audio {

struct Close
{
  void operator()(SNDFILE* file) const;
};

using Handle = std::unique_ptr<SNDFILE, Close>;

}

#endif
