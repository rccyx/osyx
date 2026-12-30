#include "audio/capture/mic.hpp"

#include "audio/capture/card.hpp"

#include <QRegularExpression>
#include <QString>
#include <cstddef>
#include <pulse/introspect.h>
#include <pulse/proplist.h>

namespace voice::audio {
namespace {

QString _property(const pa_source_info& info, const char* key)
{
  return QString::fromUtf8(pa_proplist_gets(info.proplist, key));
}

QString _tidy(const QString& description)
{
  static const QRegularExpression extra(QStringLiteral(
      R"( \([^)]*\)| (USB|Analog|Digital|Mono|Stereo|Multichannel|Surround.*)\b)"));
  if (description.startsWith("Built-in")) {
    return QStringLiteral("Built-in mic");
  }
  auto name = description;
  name = name.remove(extra).trimmed();
  return name.isEmpty() ? description : name;
}

QString _label(const pa_source_info& info)
{
  if (_property(info, PA_PROP_DEVICE_FORM_FACTOR) == "internal") {
    return QStringLiteral("Built-in mic");
  }
  for (const auto* key : {"device.nick", "alsa.card_name"}) {
    if (const auto name = _property(info, key); !name.isEmpty()) {
      return _tidy(name);
    }
  }
  const auto description = QString::fromUtf8(info.description);
  return _tidy(description.isEmpty() ? QString::fromUtf8(info.name) : description);
}

}

bool Mic::hears() const
{
  return !muted && !pressed;
}

Mic describe(const pa_source_info& info)
{
  const auto channels = static_cast<std::size_t>(info.sample_spec.channels);
  Mic mic{
      .source = info.name,
      .name = _label(info),
      .card = _property(info, "alsa.card"),
      .muted = info.mute != 0,
      .layout = {.channels = channels, .mic = {}},
      .map = info.channel_map
  };
  mic.pressed = mute_pressed(mic.card);
  if (channels > 2) {
    mic.layout.mic = mic_channel(mic.card, channels);
  }
  return mic;
}

}
