#include "audio/pulse/card.hpp"

#include <QByteArray>
#include <QList>
#include <QString>
#include <alsa/asoundlib.h>
#include <cstddef>
#include <memory>
#include <optional>

namespace voice::audio::pulse {
namespace {

struct Close
{
  void operator()(snd_ctl_t* control) const
  {
    snd_ctl_close(control);
  }
};

template <auto FREE> struct Free
{
  void operator()(auto* value) const
  {
    FREE(value);
  }
};

using Control = std::unique_ptr<snd_ctl_t, Close>;
using Info = std::unique_ptr<snd_ctl_elem_info_t, Free<snd_ctl_elem_info_free>>;
using Value = std::unique_ptr<snd_ctl_elem_value_t, Free<snd_ctl_elem_value_free>>;

Control _open(const QString& card)
{
  snd_ctl_t* control = nullptr;
  const auto name = "hw:" + card.toLatin1();
  if (card.isEmpty() ||
      snd_ctl_open(&control, name.constData(), SND_CTL_READONLY) < 0)
  {
    return {};
  }
  return Control(control);
}

Value _read(snd_ctl_t& control, const QByteArray& name)
{
  snd_ctl_elem_value_t* raw = nullptr;
  if (snd_ctl_elem_value_malloc(&raw) < 0) {
    return {};
  }
  Value value(raw);
  snd_ctl_elem_value_set_interface(raw, SND_CTL_ELEM_IFACE_MIXER);
  snd_ctl_elem_value_set_name(raw, name.constData());
  if (snd_ctl_elem_read(&control, raw) < 0) {
    return {};
  }
  return value;
}

QByteArray _wired_to(snd_ctl_t& control, std::size_t channel)
{
  const auto name = QStringLiteral("PCM %1 Capture Enum")
                        .arg(channel + 1, 2, 10, QLatin1Char('0'))
                        .toLatin1();
  const auto value = _read(control, name);
  snd_ctl_elem_info_t* raw = nullptr;
  if (!value || snd_ctl_elem_info_malloc(&raw) < 0) {
    return {};
  }
  const Info info(raw);
  snd_ctl_elem_info_set_interface(raw, SND_CTL_ELEM_IFACE_MIXER);
  snd_ctl_elem_info_set_name(raw, name.constData());
  snd_ctl_elem_info_set_item(raw,
                             snd_ctl_elem_value_get_enumerated(value.get(), 0));
  if (snd_ctl_elem_info(&control, raw) < 0) {
    return {};
  }
  return snd_ctl_elem_info_get_item_name(raw);
}

}

bool mute_pressed(const QString& card)
{
  const auto control = _open(card);
  if (!control) {
    return false;
  }
  const auto value = _read(*control, "Line In 1 Mute Capture Switch");
  return value && snd_ctl_elem_value_get_boolean(value.get(), 0) != 0;
}

std::optional<std::size_t> mic_channel(const Card& card)
{
  const auto control = _open(card.card);
  if (!control) {
    return std::nullopt;
  }
  QList<QByteArray> wires;
  for (std::size_t channel = 0; channel < card.channels; ++channel) {
    wires.append(_wired_to(*control, channel));
  }
  for (const auto* wire : {"DSP 1", "Analogue 1"}) {
    if (const auto channel = wires.indexOf(QByteArray(wire)); channel >= 0) {
      return static_cast<std::size_t>(channel);
    }
  }
  return std::nullopt;
}

}
