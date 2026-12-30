#ifndef VOICE_AUDIO_PULSE_HPP
#define VOICE_AUDIO_PULSE_HPP

#include <QString>
#include <pulse/context.h>
#include <pulse/error.h>
#include <pulse/operation.h>
#include <pulse/thread-mainloop.h>

namespace voice::audio::pulse {

struct Connection
{
  pa_threaded_mainloop* loop{};
  pa_context* context{};
};

class Locked final
{
private:
  pa_threaded_mainloop* _loop;

public:
  explicit Locked(const Connection& pulse)
      : _loop(pulse.loop)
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

[[nodiscard]] inline QString problem(const Connection& pulse)
{
  if (pulse.context == nullptr) {
    return "no sound server";
  }
  return QString::fromUtf8(pa_strerror(pa_context_errno(pulse.context)));
}

inline void release(pa_operation* operation)
{
  if (operation != nullptr) {
    pa_operation_unref(operation);
  }
}

}

#endif
