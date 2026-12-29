#include "wave/bar.hpp"

#include <QColor>
#include <algorithm>

namespace voice {

QColor faded(QColor color, double opacity)
{
  color.setAlphaF(color.alphaF() *
                  static_cast<float>(std::clamp(opacity, 0.0, 1.0)));
  return color;
}

}
