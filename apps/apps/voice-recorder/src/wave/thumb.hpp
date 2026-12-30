#ifndef VOICE_WAVE_THUMB_HPP
#define VOICE_WAVE_THUMB_HPP

#include "wave/bars.hpp"
#include "wave/mesh.hpp"

#include <vector>

namespace voice {

class Thumb : public Bars
{
  Q_OBJECT
  Q_PROPERTY(double lit MEMBER _lit NOTIFY changed)
private:
  double _lit{};

protected:
  [[nodiscard]] std::vector<Bar> bars() const override;
};

}

#endif
