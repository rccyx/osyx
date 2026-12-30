#include "wave/bars.hpp"

#include "wave/mesh.hpp"

#include <QColor>
#include <QList>
#include <QQuickItem>
#include <QSGNode>
#include <QtTypes>
#include <algorithm>
#include <cmath>

namespace voice {

double loudest(const QList<float>& levels, const Window& window)
{
  const auto last = levels.size() - 1;
  if (last < 0) {
    return 0;
  }
  if (window.count <= 1) {
    const auto at = std::clamp(window.from, 0.0, static_cast<double>(last));
    const auto left = static_cast<qsizetype>(at);
    const auto right = std::min(left + 1, last);
    return std::lerp(static_cast<double>(levels.at(left)),
                     static_cast<double>(levels.at(right)),
                     at - static_cast<double>(left));
  }
  const auto from =
      std::clamp<qsizetype>(static_cast<qsizetype>(window.from), 0, last);
  const auto end = std::clamp<qsizetype>(
      static_cast<qsizetype>(std::ceil(window.from + window.count)), from + 1,
      last + 1);
  return static_cast<double>(
      *std::max_element(levels.begin() + from, levels.begin() + end));
}

Bars::Bars()
{
  setFlag(ItemHasContents);
  connect(this, &Bars::changed, this, &QQuickItem::update);
  connect(this, &QQuickItem::widthChanged, this, &QQuickItem::update);
  connect(this, &QQuickItem::heightChanged, this, &QQuickItem::update);
}

void Bars::set_levels(const QList<float>& levels)
{
  _levels = levels;
  Q_EMIT changed();
}

const QList<float>& Bars::levels() const
{
  return _levels;
}

const QColor& Bars::accent() const
{
  return _accent;
}

const QColor& Bars::muted() const
{
  return _muted;
}

QSGNode* Bars::updatePaintNode(QSGNode* old,
                               [[maybe_unused]] UpdatePaintNodeData* data)
{
  if (old == nullptr) {
    _mesh = new_mesh();
  }
  draw(*_mesh, {.bars = bars(), .pixel = _pixel});
  return _mesh;
}

}
