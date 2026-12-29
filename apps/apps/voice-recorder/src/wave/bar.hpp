#ifndef VOICE_WAVE_BAR_HPP
#define VOICE_WAVE_BAR_HPP

#include <QColor>

namespace voice {

struct Bar
{
  double x{};
  double y{};
  double height{};
  double width{};
  QColor color;
};

[[nodiscard]] QColor faded(QColor color, double opacity);

}

#endif
