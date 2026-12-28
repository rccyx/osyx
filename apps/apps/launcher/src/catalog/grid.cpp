#include "catalog/grid.hpp"

#include <QPoint>
#include <QPointF>
#include <QRectF>
#include <QtTypes>
#include <array>
#include <cmath>
#include <cstddef>
#include <limits>

namespace launcher {
namespace {

constexpr std::array<QRectF, PAGE_SIZE> FEATURED_TILES{
    QRectF{0, 0, 5, 2},
    QRectF{5, 0, 4, 2},
    QRectF{0, 2, 3, 2},
    QRectF{3, 2, 3, 2},
    QRectF{6, 2, 3, 2},
    QRectF{9, 0, 3, 1},
    QRectF{9, 1, 3, 1},
    QRectF{9, 2, 3, 1},
    QRectF{9, 3, 3, 1}
};

}

QRectF featured_tile(int index)
{
  return FEATURED_TILES.at(static_cast<std::size_t>(index));
}

qreal travel(QPointF offset, QPoint direction)
{
  const auto forward = (offset.x() * direction.x()) + (offset.y() * direction.y());
  const auto lateral =
      std::abs((offset.x() * direction.y()) - (offset.y() * direction.x()));
  return forward <= 0.0001 ? std::numeric_limits<qreal>::infinity()
                           : forward + (lateral * 2.0);
}

}
