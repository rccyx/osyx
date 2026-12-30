#ifndef VOICE_WAVE_MESH_HPP
#define VOICE_WAVE_MESH_HPP

#include <QColor>
#include <QSGGeometryNode>
#include <span>

namespace voice {

struct Bar
{
  double x{};
  double y{};
  double height{};
  double width{};
  QColor color;
};

struct Drawing
{
  std::span<const Bar> bars;
  double pixel;
};

[[nodiscard]] QColor faded(QColor color, double opacity);
[[nodiscard]] QSGGeometryNode* new_mesh();
void draw(QSGGeometryNode& mesh, const Drawing& drawing);

}

#endif
