#ifndef VOICE_EDITOR_SELECTION_HPP
#define VOICE_EDITOR_SELECTION_HPP

#include "audio/parts.hpp"

#include <QObject>
#include <cstdint>

namespace voice {

enum class Edge : std::uint8_t
{
  start,
  end,
};

class Selection final
{
  Q_GADGET
  Q_PROPERTY(double start READ start)
  Q_PROPERTY(double end READ end)
private:
  double _length{};
  double _start{};
  double _end{};
  bool _cutting{false};

public:
  Selection() = default;
  explicit Selection(double length);

  [[nodiscard]] double start() const;
  [[nodiscard]] double end() const;
  [[nodiscard]] double at(Edge edge) const;
  [[nodiscard]] bool cutting() const;
  [[nodiscard]] bool can_keep() const;
  [[nodiscard]] bool can_cut() const;
  [[nodiscard]] audio::Parts parts() const;

  void set_cutting(bool cutting);
  void move(Edge edge, double seconds);
};

}

#endif
