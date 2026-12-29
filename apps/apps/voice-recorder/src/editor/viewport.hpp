#ifndef VOICE_EDITOR_VIEWPORT_HPP
#define VOICE_EDITOR_VIEWPORT_HPP

namespace voice {

struct Zoom
{
  double factor;
  double fraction;
};

class Viewport final
{
private:
  double _length{1};
  double _from{};
  double _to{1};

public:
  Viewport() = default;
  explicit Viewport(double length);

  [[nodiscard]] double from() const;
  [[nodiscard]] double to() const;
  [[nodiscard]] double span() const;
  [[nodiscard]] double seconds(double fraction) const;
  [[nodiscard]] double fraction(double seconds) const;

  void pan(double seconds);
  void zoom(const Zoom& zoom);
  void reveal(double seconds);
};

}

#endif
