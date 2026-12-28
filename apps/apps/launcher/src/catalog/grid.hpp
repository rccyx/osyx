#ifndef LAUNCHER_CATALOG_GRID_HPP
#define LAUNCHER_CATALOG_GRID_HPP

#include <QPoint>
#include <QPointF>
#include <QRectF>
#include <QtTypes>

namespace launcher {

inline constexpr int PAGE_SIZE = 9;

[[nodiscard]] QRectF featured_tile(int index);
[[nodiscard]] qreal travel(QPointF offset, QPoint direction);

}

#endif
