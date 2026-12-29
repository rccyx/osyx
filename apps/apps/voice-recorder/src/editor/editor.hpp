#ifndef VOICE_EDITOR_EDITOR_HPP
#define VOICE_EDITOR_EDITOR_HPP

#include "editor/cursor.hpp"
#include "editor/selection.hpp"
#include "editor/viewport.hpp"
#include "library/library.hpp"
#include "player/player.hpp"

#include <QObject>
#include <cstdint>

namespace voice {

class Editor final : public QObject
{
  Q_OBJECT
  Q_PROPERTY(double start READ start NOTIFY changed)
  Q_PROPERTY(double end READ end NOTIFY changed)
  Q_PROPERTY(bool start_picked READ start_picked NOTIFY changed)
  Q_PROPERTY(bool end_picked READ end_picked NOTIFY changed)
  Q_PROPERTY(double from READ from NOTIFY changed)
  Q_PROPERTY(double to READ to NOTIFY changed)
  Q_PROPERTY(double length READ length NOTIFY changed)
  Q_PROPERTY(bool keeping READ keeping NOTIFY changed)
  Q_PROPERTY(bool cutting READ cutting NOTIFY changed)
  Q_PROPERTY(bool cursor_over_the_cut READ cursor_over_the_cut NOTIFY cursor_moved)
private:
  enum class Picked : std::uint8_t
  {
    cursor,
    start,
    end,
  };

  enum class Confirming : std::uint8_t
  {
    nothing,
    keep,
    cut,
  };

  Player& _player;
  Library& _library;
  Selection _selection;
  Viewport _view;
  Cursor _cursor;
  Picked _picked{Picked::cursor};
  Confirming _confirming{Confirming::nothing};

public:
  Editor(Player& player, Library& library);

  [[nodiscard]] double start() const;
  [[nodiscard]] double end() const;
  [[nodiscard]] bool start_picked() const;
  [[nodiscard]] bool end_picked() const;
  [[nodiscard]] double from() const;
  [[nodiscard]] double to() const;
  [[nodiscard]] double length() const;
  [[nodiscard]] bool keeping() const;
  [[nodiscard]] bool cutting() const;
  [[nodiscard]] bool cursor_over_the_cut() const;
  Q_INVOKABLE [[nodiscard]] double position() const;

  Q_INVOKABLE void begin();
  Q_INVOKABLE void toggle();
  Q_INVOKABLE void nudge(int way, bool far);

  Q_INVOKABLE void drag_cursor(double fraction);
  Q_INVOKABLE void drop_cursor();

  Q_INVOKABLE void pick_start();
  Q_INVOKABLE void pick_end();
  Q_INVOKABLE void pick_next(int way);
  Q_INVOKABLE void drag_handle(double fraction);
  Q_INVOKABLE void drag_handle_past(int way, double elapsed);

  Q_INVOKABLE void pan(double seconds);
  Q_INVOKABLE void zoom(double factor, double fraction);
  Q_INVOKABLE void zoom_selection(double factor);
  Q_INVOKABLE void follow(double seconds);

  Q_INVOKABLE void keep();
  Q_INVOKABLE void cut();
  Q_INVOKABLE void enter();
  Q_INVOKABLE void leave();

Q_SIGNALS:
  void changed();
  void cursor_moved();
  void left();

private:
  [[nodiscard]] Edge _picked_edge() const;
  void _pick(Picked picked);
  void _move_handle(double seconds);
  void _confirm(Confirming choice);
};

}

#endif
