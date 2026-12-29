#ifndef VOICE_EDITOR_CURSOR_HPP
#define VOICE_EDITOR_CURSOR_HPP

#include "editor/selection.hpp"
#include "player/player.hpp"

#include <optional>

namespace voice {

class Cursor final
{
private:
  Player& _player;
  const Selection& _selection;
  std::optional<double> _dragged_to;
  bool _resume{false};

public:
  Cursor(Player& player, const Selection& selection);
  ~Cursor() = default;
  Cursor(const Cursor&) = delete;
  Cursor& operator=(const Cursor&) = delete;
  Cursor(Cursor&&) = delete;
  Cursor& operator=(Cursor&&) = delete;

  [[nodiscard]] double position() const;
  [[nodiscard]] bool over_the_cut() const;

  void put(double seconds);
  void step(double seconds);
  void rewind();
  void toggle();

  [[nodiscard]] bool dragging() const;
  void drag(double seconds);
  void drop();
};

}

#endif
