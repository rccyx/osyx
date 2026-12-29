#include "editor/editor.hpp"

#include "editor/cursor.hpp"
#include "editor/selection.hpp"
#include "editor/viewport.hpp"
#include "library/library.hpp"
#include "player/player.hpp"

#include <QObject>
#include <utility>

namespace voice {

Editor::Editor(Player& player, Library& library)
    : _player(player)
    , _library(library)
    , _cursor(player, _selection)
{
}

double Editor::start() const
{
  return _selection.start();
}

double Editor::end() const
{
  return _selection.end();
}

bool Editor::start_picked() const
{
  return _picked == Picked::start;
}

bool Editor::end_picked() const
{
  return _picked == Picked::end;
}

double Editor::from() const
{
  return _view.from();
}

double Editor::to() const
{
  return _view.to();
}

double Editor::length() const
{
  return _player.length();
}

bool Editor::keeping() const
{
  return _confirming == Confirming::keep;
}

bool Editor::cutting() const
{
  return _confirming == Confirming::cut;
}

bool Editor::cursor_over_the_cut() const
{
  return _cursor.over_the_cut();
}

double Editor::position() const
{
  return _cursor.position();
}

void Editor::begin()
{
  _player.load();
  _selection = Selection(_player.length());
  _view = Viewport(_player.length());
  _picked = Picked::cursor;
  _confirming = Confirming::nothing;
  _cursor.rewind();
  Q_EMIT cursor_moved();
  Q_EMIT changed();
}

void Editor::toggle()
{
  _cursor.toggle();
  if (_player.playing()) {
    _view.reveal(position());
  }
  Q_EMIT cursor_moved();
  Q_EMIT changed();
}

void Editor::nudge(int way, bool far)
{
  if (_picked == Picked::cursor) {
    _cursor.step(way * (far ? 5.0 : 1.0));
    _view.reveal(position());
    Q_EMIT cursor_moved();
  }
  else {
    const auto step = far ? 1.0 : 0.1;
    _move_handle(_selection.at(_picked_edge()) + (way * step));
    _view.reveal(_selection.at(_picked_edge()));
  }
  Q_EMIT changed();
}

void Editor::drag_cursor(double fraction)
{
  if (!_cursor.dragging()) {
    _pick(Picked::cursor);
  }
  _cursor.drag(_view.seconds(fraction));
  Q_EMIT cursor_moved();
}

void Editor::drop_cursor()
{
  if (_cursor.dragging()) {
    _cursor.drop();
    Q_EMIT cursor_moved();
  }
}

void Editor::pick_start()
{
  _pick(Picked::start);
}

void Editor::pick_end()
{
  _pick(Picked::end);
}

void Editor::pick_next(int way)
{
  constexpr int COUNT = 3;
  _pick(static_cast<Picked>((std::to_underlying(_picked) + way + COUNT) % COUNT));
}

void Editor::drag_handle(double fraction)
{
  _move_handle(_view.seconds(fraction));
}

void Editor::drag_handle_past(int way, double elapsed)
{
  constexpr double VIEWS_A_SECOND = 0.9;
  _view.pan(way * _view.span() * VIEWS_A_SECOND * elapsed);
  _move_handle(way < 0 ? _view.from() : _view.to());
}

void Editor::pan(double seconds)
{
  _view.pan(seconds);
  Q_EMIT changed();
}

void Editor::zoom(double factor, double fraction)
{
  _view.zoom({.factor = factor, .fraction = fraction});
  Q_EMIT changed();
}

void Editor::zoom_selection(double factor)
{
  zoom(factor, _view.fraction((start() + end()) / 2));
}

void Editor::follow(double seconds)
{
  if (_player.playing() && seconds > _view.to()) {
    pan(seconds - _view.from());
  }
}

void Editor::keep()
{
  if (!_selection.can_keep()) {
    return;
  }
  if (!keeping()) {
    _confirm(Confirming::keep);
    return;
  }
  _library.save_trimmed(_selection.parts());
  Q_EMIT left();
}

void Editor::cut()
{
  if (!_selection.can_cut()) {
    return;
  }
  if (!cutting()) {
    _confirm(Confirming::cut);
    return;
  }
  _library.save_cut(_selection.parts());
  Q_EMIT left();
}

void Editor::enter()
{
  switch (_confirming) {
    case Confirming::nothing:
      toggle();
      return;
    case Confirming::keep:
      keep();
      return;
    case Confirming::cut:
      cut();
      return;
  }
}

void Editor::leave()
{
  if (_confirming == Confirming::nothing) {
    Q_EMIT left();
    return;
  }
  _confirm(Confirming::nothing);
}

Edge Editor::_picked_edge() const
{
  return start_picked() ? Edge::start : Edge::end;
}

void Editor::_pick(Picked picked)
{
  _picked = picked;
  Q_EMIT changed();
}

void Editor::_move_handle(double seconds)
{
  _player.pause();
  _selection.move(_picked_edge(), seconds);
  _cursor.put(position());
  Q_EMIT cursor_moved();
  Q_EMIT changed();
}

void Editor::_confirm(Confirming choice)
{
  _confirming = choice;
  if (_selection.cutting() != cutting()) {
    _player.pause();
    _selection.set_cutting(cutting());
    _cursor.rewind();
    Q_EMIT cursor_moved();
  }
  Q_EMIT changed();
}

}
