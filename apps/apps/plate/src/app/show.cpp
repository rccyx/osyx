#include "app/show.hpp"

#include "app/app.hpp"
#include "app/diagnostic.hpp"
#include "machine/load.hpp"
#include "machine/machine.hpp"
#include "scene/layout.hpp"
#include "scene/scene.hpp"
#include "terminal/input.hpp"
#include "terminal/terminal.hpp"
#include "theme/file.hpp"
#include "theme/flavor.hpp"
#include "theme/theme.hpp"

#include <algorithm>
#include <chrono>
#include <cstddef>
#include <functional>
#include <optional>
#include <ryx/ryx.hpp>
#include <span>
#include <system_error>
#include <utility>

namespace plate {
namespace {
using namespace std::chrono_literals;
using Clock = std::chrono::steady_clock;
using Check = ryx::Result<void, std::error_code>;

constexpr auto FRAME = std::chrono::nanoseconds(1s) / 60;
constexpr auto REFRESH = 1s;
constexpr auto PATIENCE = 3s;

class Show final
{
private:
  std::reference_wrapper<Scene> _scene;
  std::reference_wrapper<Terminal> _terminal;
  Theme _theme;
  Machine _machine{read_machine()};
  Load _load;
  Layout _layout;
  Clock::time_point _start{Clock::now()};
  Clock::time_point _next_frame{_start};
  Clock::time_point _next_refresh{_start + REFRESH};
  Clock::time_point _sent{_start};
  int _waiting{};
  bool _stale{true};
  bool _refused{};
  bool _done{};
  RunOutcome _read{ryx::ok()};
  RunOutcome _dressed{ryx::ok()};
  std::optional<Theme> _last_good;

  void _resize()
  {
    _layout = arrange(_terminal.get().size());
    _terminal.get().clear();
    _stale = true;
  }

  void _handle(Event event)
  {
    switch (event) {
      case Event::quit:
        _done = true;
        break;
      case Event::resize:
        _resize();
        break;
      case Event::shown:
        _waiting = std::max(0, _waiting - 1);
        break;
      case Event::refused:
        _refused = true;
        break;
      case Event::settled:
        break;
    }
  }

  [[nodiscard]] auto _check_answer(Clock::time_point now) const
  {
    return ryx::run<"PictureUnanswered">([this, now]() -> Check {
             if (_refused) {
               return ryx::err(std::make_error_code(std::errc::io_error));
             }
             if (_waiting > 0 && now - _sent > PATIENCE) {
               return ryx::err(std::make_error_code(std::errc::timed_out));
             }
             return ryx::ok();
           })
        .msg<"can't show pictures here, open Kitty">();
  }

  void _refresh(Clock::time_point now)
  {
    if (now < _next_refresh) {
      return;
    }
    _next_refresh = now + REFRESH;
    auto machine = _machine;
    refresh(machine);
    _stale = _stale || machine != _machine;
    _machine = std::move(machine);
    _read =
        diagnose(load_flavor(settings_folder())).transform([this](Theme theme) {
          _stale = _stale || theme != _theme;
          _theme = std::move(theme);
        });
  }

  [[nodiscard]] auto _wear(const Theme& theme, double seconds)
  {
    return ryx::run<"TextureInvalid">([this, &theme, seconds] {
             return _scene.get().prepare(
                 {.machine = _machine, .theme = theme, .layout = _layout},
                 seconds);
           })
        .msg<"can't draw this texture">();
  }

  [[nodiscard]] RunOutcome _dress(double seconds)
  {
    if (!_stale) {
      return ryx::ok();
    }
    _dressed = diagnose(_wear(_theme, seconds));
    if (_dressed) {
      _last_good = _theme;
      return ryx::ok();
    }
    if (!_last_good) {
      return _dressed;
    }
    return diagnose(_wear(*_last_good, seconds));
  }

  [[nodiscard]] Check _show_badge(double seconds)
  {
    ++_waiting;
    return _terminal.get().show({.layer = Layer::badge, .box = _layout.badge},
                                [this, seconds](std::span<std::byte> pixels) {
                                  _scene.get().draw_badge(seconds, pixels);
                                });
  }

  [[nodiscard]] Check _show_bars(double seconds)
  {
    ++_waiting;
    _load.update(seconds);
    return _terminal.get().show(
        {.layer = Layer::bars, .box = _scene.get().bars()},
        [this, seconds](std::span<std::byte> pixels) {
          _scene.get().draw_bars({.seconds = seconds, .levels = _load.levels()},
                                 pixels);
        });
  }

  [[nodiscard]] Check _show_card(double seconds)
  {
    if (!std::exchange(_stale, false) && !text_moves(seconds)) {
      return ryx::ok();
    }
    ++_waiting;
    return _terminal.get().show({.layer = Layer::card, .box = _layout.card},
                                [this, seconds](std::span<std::byte> pixels) {
                                  _scene.get().draw_text(seconds, pixels);
                                });
  }

  [[nodiscard]] auto _send(double seconds)
  {
    return ryx::run<"PictureUnsent">([this, seconds] {
             _sent = Clock::now();
             return _show_badge(seconds)
                 .and_then([this, seconds] { return _show_bars(seconds); })
                 .and_then([this, seconds] { return _show_card(seconds); })
                 .and_then([this] {
                   Scene::finish();
                   return _terminal.get().flush();
                 });
           })
        .msg<"can't send the picture">();
  }

  [[nodiscard]] RunOutcome _draw(double seconds)
  {
    return _dress(seconds).and_then(
        [this, seconds] { return diagnose(_send(seconds)); });
  }

  [[nodiscard]] RunOutcome _draw_next(Clock::time_point now)
  {
    if (_waiting > 0 || now < _next_frame) {
      return ryx::ok();
    }
    _next_frame = std::max(_next_frame + FRAME, now);
    _refresh(now);
    const std::chrono::duration<double> age = now - _start;
    return _draw(age.count());
  }

  [[nodiscard]] RunOutcome _advance()
  {
    const auto now = Clock::now();
    return diagnose(_check_answer(now)).and_then([this, now] {
      return _draw_next(now);
    });
  }

  [[nodiscard]] std::chrono::nanoseconds _time_left() const
  {
    if (_waiting > 0) {
      return 100ms;
    }
    return std::max(_next_frame - Clock::now(), Clock::duration::zero());
  }

public:
  Show(Stage stage, Theme theme)
      : _scene(stage.scene)
      , _terminal(stage.terminal)
      , _theme(std::move(theme))
  {
    _resize();
  }

  [[nodiscard]] RunOutcome play()
  {
    while (!_done) {
      if (auto advanced = _advance(); !advanced) {
        return advanced;
      }
      for (const auto event : _terminal.get().wait(_time_left())) {
        _handle(event);
      }
    }
    return _read.and_then([this] { return _dressed; });
  }
};
}

RunOutcome show(Stage stage, Theme theme)
{
  return Show(stage, std::move(theme)).play();
}
}
