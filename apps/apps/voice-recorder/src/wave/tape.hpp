#ifndef VOICE_WAVE_TAPE_HPP
#define VOICE_WAVE_TAPE_HPP

#include "wave/bars.hpp"
#include "wave/mesh.hpp"

#include <vector>

namespace voice {

class Tape : public Bars
{
  Q_OBJECT
  Q_PROPERTY(double seconds MEMBER _seconds NOTIFY changed)
  Q_PROPERTY(double skipped MEMBER _skipped NOTIFY changed)
  Q_PROPERTY(double zoom MEMBER _zoom NOTIFY changed)
  Q_PROPERTY(double strength MEMBER _strength NOTIFY changed)
  Q_PROPERTY(bool live MEMBER _live NOTIFY changed)
private:
  double _seconds{};
  double _skipped{};
  double _zoom{1};
  double _strength{1};
  bool _live{false};

public:
  Q_INVOKABLE [[nodiscard]] double seconds_in(double pixels) const;
  Q_INVOKABLE [[nodiscard]] double within_reach(double zoom) const;

protected:
  [[nodiscard]] std::vector<Bar> bars() const override;

private:
  void _add_wave(std::vector<Bar>& drawn) const;
  void _add_dots(std::vector<Bar>& drawn) const;
  [[nodiscard]] double _now() const;
  [[nodiscard]] double _reach() const;
};

}

#endif
