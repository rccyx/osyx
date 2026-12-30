#include "wave/mesh.hpp"

#include <QColor>
#include <QPointF>
#include <QSGGeometry>
#include <QSGGeometryNode>
#include <QSGNode>
#include <QSGVertexColorMaterial>
#include <QtTypes>
#include <algorithm>
#include <array>
#include <cmath>
#include <cstddef>
#include <memory>
#include <numbers>
#include <span>

namespace voice {
namespace {

constexpr int ROUND = 7;
constexpr int EDGE = 2 * ROUND;
constexpr int CORNERS = 2 * EDGE;
constexpr int INDEXES = (3 * (EDGE - 2)) + (6 * EDGE);

using Outline = std::array<QPointF, EDGE>;

const Outline& _capsule()
{
  static const auto points = [] {
    Outline outline;
    for (int at = 0; at < EDGE; ++at) {
      const auto step = at < ROUND ? at : at - 1;
      const auto angle = std::numbers::pi * step / (ROUND - 1);
      outline.at(static_cast<std::size_t>(at)) = {std::cos(angle),
                                                  std::sin(angle)};
    }
    return outline;
  }();
  return points;
}

QSGGeometry::ColoredPoint2D _corner(const QPointF& at, const QColor& color)
{
  const auto channel = [&color](int value) {
    return static_cast<uchar>(value * color.alpha() / 255);
  };
  QSGGeometry::ColoredPoint2D point{};
  point.set(static_cast<float>(at.x()), static_cast<float>(at.y()),
            channel(color.red()), channel(color.green()), channel(color.blue()),
            static_cast<uchar>(color.alpha()));
  return point;
}

struct Brush
{
  std::span<QSGGeometry::ColoredPoint2D> corners;
  double pixel;
};

void _paint(const Brush& brush, const Bar& bar)
{
  const auto radius = bar.width / 2;
  const auto reach = std::max(0.0, (bar.height - bar.width) / 2);
  const auto inner = std::max(0.0, radius - (brush.pixel / 2));
  const auto outer = radius + (brush.pixel / 2);
  const auto clear = faded(bar.color, 0);
  for (std::size_t at = 0; at < EDGE; ++at) {
    const auto& side = _capsule().at(at);
    const QPointF middle(bar.x, bar.y + (at < ROUND ? reach : -reach));
    brush.corners[at] = _corner(middle + (side * inner), bar.color);
    brush.corners[EDGE + at] = _corner(middle + (side * outer), clear);
  }
}

void _connect(std::span<quint16> indexes, int first)
{
  std::size_t at = 0;
  const auto add = [&](int corner) {
    indexes[at++] = static_cast<quint16>(first + corner);
  };
  for (int corner = 1; corner < EDGE - 1; ++corner) {
    add(0);
    add(corner);
    add(corner + 1);
  }
  for (int corner = 0; corner < EDGE; ++corner) {
    const auto next = (corner + 1) % EDGE;
    add(corner);
    add(EDGE + corner);
    add(next);
    add(next);
    add(EDGE + corner);
    add(EDGE + next);
  }
}

void _resize(QSGGeometry& geometry, std::size_t bars)
{
  const auto count = static_cast<int>(bars);
  if (geometry.vertexCount() == count * CORNERS) {
    return;
  }
  geometry.allocate(count * CORNERS, count * INDEXES);
  const std::span indexes(geometry.indexDataAsUShort(), bars * INDEXES);
  for (std::size_t at = 0; at < bars; ++at) {
    _connect(indexes.subspan(at * INDEXES, INDEXES),
             static_cast<int>(at) * CORNERS);
  }
}

}

QColor faded(QColor color, double opacity)
{
  color.setAlphaF(color.alphaF() *
                  static_cast<float>(std::clamp(opacity, 0.0, 1.0)));
  return color;
}

QSGGeometryNode* new_mesh()
{
  auto node = std::make_unique<QSGGeometryNode>();
  auto geometry = std::make_unique<QSGGeometry>(
      QSGGeometry::defaultAttributes_ColoredPoint2D(), 0, 0,
      QSGGeometry::UnsignedShortType);
  geometry->setDrawingMode(QSGGeometry::DrawTriangles);
  node->setGeometry(geometry.release());
  node->setMaterial(std::make_unique<QSGVertexColorMaterial>().release());
  node->setFlags(QSGNode::OwnsGeometry | QSGNode::OwnsMaterial);
  return node.release();
}

void draw(QSGGeometryNode& mesh, const Drawing& drawing)
{
  constexpr std::size_t MOST = 65535 / CORNERS;
  const auto bars = drawing.bars.first(std::min(drawing.bars.size(), MOST));
  auto& geometry = *mesh.geometry();
  _resize(geometry, bars.size());
  const std::span corners(geometry.vertexDataAsColoredPoint2D(),
                          bars.size() * CORNERS);
  for (std::size_t at = 0; at < bars.size(); ++at) {
    _paint({.corners = corners.subspan(at * CORNERS, CORNERS),
            .pixel = drawing.pixel},
           bars[at]);
  }
  mesh.markDirty(QSGNode::DirtyGeometry);
}

}
