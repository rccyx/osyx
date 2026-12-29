#include "audio/file/handle.hpp"

#include <sndfile.h>

namespace voice::audio {

void Close::operator()(SNDFILE* file) const
{
  sf_close(file);
}

}
