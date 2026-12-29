#ifndef VOICE_AUDIO_PULSE_SERVER_HPP
#define VOICE_AUDIO_PULSE_SERVER_HPP

#include "audio/pulse/mic.hpp"

#include <QObject>
#include <QTimer>
#include <cstdint>
#include <memory>
#include <optional>
#include <pulse/context.h>
#include <pulse/introspect.h>
#include <pulse/subscribe.h>
#include <pulse/thread-mainloop.h>

namespace voice::audio::pulse {

class Server final : public QObject
{
  Q_OBJECT
private:
  pa_threaded_mainloop* _loop;
  pa_context* _context{};
  std::optional<Mic> _mic;
  QTimer _retry;
  QTimer _button;

public:
  Server();
  ~Server() override;
  Server(const Server&) = delete;
  Server& operator=(const Server&) = delete;
  Server(Server&&) = delete;
  Server& operator=(Server&&) = delete;

  [[nodiscard]] const std::optional<Mic>& mic() const;
  [[nodiscard]] pa_threaded_mainloop* loop() const;
  [[nodiscard]] pa_context* context() const;

Q_SIGNALS:
  void mic_changed();

private:
  void _connect();
  void _disconnect();
  void _check_button();
  void _use(const std::optional<Mic>& mic);
  static void _ask(pa_context* context, void* self);
  static void _on_state(pa_context* context, void* self);
  static void _on_event(pa_context* context, pa_subscription_event_type_t event,
                        std::uint32_t index, void* self);
  static void _on_server(pa_context* context, const pa_server_info* info,
                         void* self);
  static void _on_source(pa_context* context, const pa_source_info* info, int end,
                         void* self);
};

}

#endif
