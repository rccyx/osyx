#ifndef VOICE_AUDIO_AUDIO_HPP
#define VOICE_AUDIO_AUDIO_HPP

#include "audio/capture/capture.hpp"   // IWYU pragma: export
#include "audio/capture/mic.hpp"       // IWYU pragma: export
#include "audio/playback/playback.hpp" // IWYU pragma: export
#include "audio/pulse.hpp"

#include <QObject>
#include <QTimer>
#include <cstdint>
#include <memory>
#include <optional>
#include <pulse/context.h>
#include <pulse/introspect.h>
#include <pulse/subscribe.h>

namespace voice::audio {

class Audio final : public QObject
{
  Q_OBJECT
private:
  pulse::Connection _pulse;
  std::optional<Mic> _mic;
  QTimer _retry;
  QTimer _button;

public:
  Audio();
  ~Audio() override;
  Audio(const Audio&) = delete;
  Audio& operator=(const Audio&) = delete;
  Audio(Audio&&) = delete;
  Audio& operator=(Audio&&) = delete;

  [[nodiscard]] const std::optional<Mic>& mic() const;
  [[nodiscard]] std::unique_ptr<Capture> listen(const Mic& mic) const;
  [[nodiscard]] std::unique_ptr<Playback> play(const Track& track) const;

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
