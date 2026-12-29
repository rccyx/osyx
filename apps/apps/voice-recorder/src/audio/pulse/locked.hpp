#ifndef VOICE_AUDIO_PULSE_LOCKED_HPP
#define VOICE_AUDIO_PULSE_LOCKED_HPP

#include <pulse/thread-mainloop.h>

namespace voice::audio::pulse {

class Locked final
{
private:
  pa_threaded_mainloop* _loop;

public:
  explicit Locked(pa_threaded_mainloop* loop)
      : _loop(loop)
  {
    pa_threaded_mainloop_lock(_loop);
  }
  ~Locked()
  {
    pa_threaded_mainloop_unlock(_loop);
  }
  Locked(const Locked&) = delete;
  Locked& operator=(const Locked&) = delete;
  Locked(Locked&&) = delete;
  Locked& operator=(Locked&&) = delete;
};

}

#endif
