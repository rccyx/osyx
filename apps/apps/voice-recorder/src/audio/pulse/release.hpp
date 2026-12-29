#ifndef VOICE_AUDIO_PULSE_RELEASE_HPP
#define VOICE_AUDIO_PULSE_RELEASE_HPP

#include <pulse/operation.h>

namespace voice::audio::pulse {

inline void release(pa_operation* operation)
{
  if (operation != nullptr) {
    pa_operation_unref(operation);
  }
}

}

#endif
