#ifndef VOICE_WAVE_MESH_HPP
#define VOICE_WAVE_MESH_HPP

#include "wave/bar.hpp"

#include <QSGGeometryNode>
#include <span>

namespace voice {

struct Drawing
{
  std::span<const Bar> bars;
  double pixel;
};

[[nodiscard]] QSGGeometryNode* new_mesh();
void draw(QSGGeometryNode& mesh, const Drawing& drawing);

}

#endif
