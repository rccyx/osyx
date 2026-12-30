#ifndef VOICE_WAVE_STRIP_HPP
#define VOICE_WAVE_STRIP_HPP

#include "wave/bars.hpp"
#include "wave/mesh.hpp"

#include <vector>

namespace voice {

class Strip : public Bars
{
  Q_OBJECT
  Q_PROPERTY(double from MEMBER _from NOTIFY changed)
  Q_PROPERTY(double to MEMBER _to NOTIFY changed)
  Q_PROPERTY(double start MEMBER _start NOTIFY changed)
  Q_PROPERTY(double end MEMBER _end NOTIFY changed)
  Q_PROPERTY(double flip MEMBER _flip NOTIFY changed)
private:
  struct Spot
  {
    double x;
    double loudness;
  };

  double _from{};
  double _to{1};
  double _start{};
  double _end{};
  double _flip{};

protected:
  [[nodiscard]] std::vector<Bar> bars() const override;

private:
  void _add(std::vector<Bar>& drawn, const Spot& spot) const;
  [[nodiscard]] double _shown() const;
  [[nodiscard]] double _x(double seconds) const;
};

}

#endif
