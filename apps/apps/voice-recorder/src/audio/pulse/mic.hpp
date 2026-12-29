#ifndef VOICE_AUDIO_PULSE_MIC_HPP
#define VOICE_AUDIO_PULSE_MIC_HPP

#include "audio/capture/channels.hpp"

#include <QByteArray>
#include <QString>
#include <pulse/channelmap.h>
#include <pulse/introspect.h>

namespace voice::audio::pulse {

struct Mic
{
  QByteArray source;
  QString name;
  QString card;
  bool muted{};
  bool pressed{};
  Layout layout;
  pa_channel_map map{};

  [[nodiscard]] bool hears() const;
};

[[nodiscard]] Mic describe(const pa_source_info& info);
[[nodiscard]] QString tidy(const QString& description);

}

#endif
