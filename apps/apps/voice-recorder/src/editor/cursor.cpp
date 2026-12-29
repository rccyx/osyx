#include "editor/cursor.hpp"

#include "audio/parts.hpp"
#include "editor/selection.hpp"
#include "player/player.hpp"

#include <algorithm>
#include <optional>
#include <utility>

namespace voice {

Cursor::Cursor(Player& player, const Selection& selection)
    : _player(player)
    , _selection(selection)
{
}

double Cursor::position() const
{
  return _dragged_to.value_or(_player.position());
}

bool Cursor::over_the_cut() const
{
  return _dragged_to &&
         audio::nearest(_selection.parts(), *_dragged_to) != *_dragged_to;
}

void Cursor::put(double seconds)
{
  _player.seek(audio::nearest(_selection.parts(), seconds));
}

void Cursor::step(double seconds)
{
  const auto target = position() + seconds;
  const bool in_the_cut = _selection.cutting() && target > _selection.start() &&
                          target < _selection.end();
  const auto other_side = seconds > 0 ? _selection.end() : _selection.start();
  put(in_the_cut ? other_side : target);
}

void Cursor::rewind()
{
  _dragged_to.reset();
  put(_selection.parts().front().start);
}

void Cursor::toggle()
{
  if (_player.playing()) {
    _player.pause();
    return;
  }
  constexpr double AT_THE_END = 0.05;
  put(position());
  if (position() >= _selection.parts().back().end - AT_THE_END) {
    rewind();
  }
  _player.play(_selection.parts());
}

bool Cursor::dragging() const
{
  return _dragged_to.has_value();
}

void Cursor::drag(double seconds)
{
  if (!dragging()) {
    _resume = _player.playing();
    _player.pause();
  }
  const auto parts = _selection.parts();
  _dragged_to = std::clamp(seconds, parts.front().start, parts.back().end);
}

void Cursor::drop()
{
  put(position());
  _dragged_to.reset();
  if (std::exchange(_resume, false)) {
    toggle();
  }
}

}
