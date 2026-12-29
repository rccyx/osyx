#ifndef VOICE_AUDIO_PARTS_HPP
#define VOICE_AUDIO_PARTS_HPP

#include <vector>

namespace voice::audio {

struct Part
{
  double start{};
  double end{};

  [[nodiscard]] double seconds() const;
  [[nodiscard]] double nearest(double second) const;
};

using Parts = std::vector<Part>;

[[nodiscard]] double nearest(const Parts& parts, double second);
[[nodiscard]] Parts remaining(const Parts& parts, double from);
[[nodiscard]] double second_after(const Parts& parts, double played);

}

#endif
