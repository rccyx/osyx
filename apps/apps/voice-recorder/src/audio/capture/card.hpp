#ifndef VOICE_AUDIO_CAPTURE_CARD_HPP
#define VOICE_AUDIO_CAPTURE_CARD_HPP

#include <QString>
#include <cstddef>
#include <optional>

namespace voice::audio {

[[nodiscard]] std::optional<std::size_t> mic_channel(const QString& card,
                                                     std::size_t channels);
[[nodiscard]] bool mute_pressed(const QString& card);

}

#endif
