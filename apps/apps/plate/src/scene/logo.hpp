#ifndef PLATE_SCENE_LOGO_HPP
#define PLATE_SCENE_LOGO_HPP

#include "scene/gpu.hpp"

#include <ryx/result.hpp>

namespace plate {
[[nodiscard]] ryx::Result<void, GpuError> measure_logo(Texture& outline);
}

#endif
