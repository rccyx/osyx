#ifndef PLATE_SCENE_OUTLINE_HPP
#define PLATE_SCENE_OUTLINE_HPP

#include <array>
#include <string_view>
#include <vector>

namespace plate {
using Segment = std::array<float, 4>;

[[nodiscard]] std::vector<Segment> trace_outline(std::string_view svg);
}

#endif
