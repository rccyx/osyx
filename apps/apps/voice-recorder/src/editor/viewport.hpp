#ifndef VOICE_EDITOR_VIEWPORT_HPP
#define VOICE_EDITOR_VIEWPORT_HPP

#include <QObject>

namespace voice {

struct Zoom
{
  double factor;
  double fraction;
};

class Viewport final
{
  Q_GADGET
  Q_PROPERTY(double from READ from)
  Q_PROPERTY(double to READ to)
  Q_PROPERTY(double length READ length)
private:
  double _length{1};
  double _from{};
  double _to{1};

public:
  Viewport() = default;
  explicit Viewport(double length);

  [[nodiscard]] double from() const;
  [[nodiscard]] double to() const;
  [[nodiscard]] double length() const;
  [[nodiscard]] double span() const;
  [[nodiscard]] double seconds(double fraction) const;
  [[nodiscard]] double fraction(double seconds) const;

  void pan(double seconds);
  void zoom(const Zoom& zoom);
  void reveal(double seconds);
};

}

#endif
