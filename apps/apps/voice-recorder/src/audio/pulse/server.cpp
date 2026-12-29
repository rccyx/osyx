#include "audio/pulse/server.hpp"

#include "audio/pulse/card.hpp"
#include "audio/pulse/locked.hpp"
#include "audio/pulse/mic.hpp"
#include "audio/pulse/release.hpp"

#include <QObject>
#include <QTimer>
#include <cstdint>
#include <optional>
#include <pulse/context.h>
#include <pulse/def.h>
#include <pulse/introspect.h>
#include <pulse/subscribe.h>
#include <pulse/thread-mainloop.h>

namespace voice::audio::pulse {

Server::Server()
    : _loop(pa_threaded_mainloop_new())
{
  _retry.setSingleShot(true);
  _retry.setInterval(1000);
  connect(&_retry, &QTimer::timeout, this, [this] {
    _disconnect();
    _connect();
  });
  _button.setInterval(500);
  connect(&_button, &QTimer::timeout, this, &Server::_check_button);
  _button.start();
  pa_threaded_mainloop_start(_loop);
  _connect();
}

Server::~Server()
{
  _disconnect();
  pa_threaded_mainloop_stop(_loop);
  pa_threaded_mainloop_free(_loop);
}

const std::optional<Mic>& Server::mic() const
{
  return _mic;
}

pa_threaded_mainloop* Server::loop() const
{
  return _loop;
}

pa_context* Server::context() const
{
  return _context;
}

void Server::_connect()
{
  const Locked locked(_loop);
  _context = pa_context_new(pa_threaded_mainloop_get_api(_loop), "Voice Recorder");
  pa_context_set_state_callback(_context, _on_state, this);
  pa_context_set_subscribe_callback(_context, _on_event, this);
  if (pa_context_connect(_context, nullptr, PA_CONTEXT_NOFLAGS, nullptr) < 0) {
    _retry.start();
  }
}

void Server::_disconnect()
{
  const Locked locked(_loop);
  pa_context_set_state_callback(_context, nullptr, nullptr);
  pa_context_set_subscribe_callback(_context, nullptr, nullptr);
  pa_context_disconnect(_context);
  pa_context_unref(_context);
  _context = nullptr;
}

void Server::_check_button()
{
  if (!_mic || _mic->pressed == mute_pressed(_mic->card)) {
    return;
  }
  _mic->pressed = !_mic->pressed;
  Q_EMIT mic_changed();
}

void Server::_use(const std::optional<Mic>& mic)
{
  _mic = mic;
  Q_EMIT mic_changed();
}

void Server::_ask(pa_context* context, void* self)
{
  release(pa_context_get_server_info(context, _on_server, self));
}

void Server::_on_state(pa_context* context, void* self)
{
  auto* server = static_cast<Server*>(self);
  const auto state = pa_context_get_state(context);
  if (state == PA_CONTEXT_READY) {
    // NOLINTNEXTLINE(clang-analyzer-optin.core.EnumCastOutOfRange)
    constexpr auto EVENTS = static_cast<pa_subscription_mask_t>(
        PA_SUBSCRIPTION_MASK_SOURCE | PA_SUBSCRIPTION_MASK_SERVER);
    release(pa_context_subscribe(context, EVENTS, nullptr, nullptr));
    _ask(context, self);
  }
  if (!PA_CONTEXT_IS_GOOD(state)) {
    QTimer::singleShot(0, server, [server] {
      server->_use(std::nullopt);
      server->_retry.start();
    });
  }
}

void Server::_on_event(pa_context* context,
                       [[maybe_unused]] pa_subscription_event_type_t event,
                       [[maybe_unused]] std::uint32_t index, void* self)
{
  _ask(context, self);
}

void Server::_on_server(pa_context* context, const pa_server_info* info,
                        void* self)
{
  if (info != nullptr && info->default_source_name != nullptr) {
    release(pa_context_get_source_info_by_name(context, info->default_source_name,
                                               _on_source, self));
  }
}

void Server::_on_source([[maybe_unused]] pa_context* context,
                        const pa_source_info* info, int end, void* self)
{
  auto* server = static_cast<Server*>(self);
  if (end > 0) {
    return;
  }
  const bool real = info != nullptr && info->monitor_of_sink == PA_INVALID_INDEX;
  const auto mic = real ? std::optional(describe(*info)) : std::nullopt;
  QTimer::singleShot(0, server, [server, mic] { server->_use(mic); });
}

}
