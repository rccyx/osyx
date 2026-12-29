#ifndef VOICE_AUDIO_PULSE_CARD_HPP
#define VOICE_AUDIO_PULSE_CARD_HPP

#include <QString>
#include <cstddef>
#include <optional>

namespace voice::audio::pulse {

struct Card
{
  QString card;
  std::size_t channels{};
};

[[nodiscard]] std::optional<std::size_t> mic_channel(const Card& card);
[[nodiscard]] bool mute_pressed(const QString& card);

}

#endif
