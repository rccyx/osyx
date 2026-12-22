#include "app/app.hpp"

#include "app/diagnostic.hpp"
#include "app/show.hpp"
#include "scene/scene.hpp"
#include "terminal/terminal.hpp"
#include "theme/file.hpp"
#include "theme/flavor.hpp"
#include "theme/theme.hpp"

#include <cstdlib>
#include <ryx/ryx.hpp>
#include <system_error>
#include <utility>

namespace plate {
namespace {
auto _open_gpu(Scene& scene)
{
  return ryx::run<"GpuUnavailable">([&scene] { return scene.open(); })
      .msg<"can't use the GPU">();
}

auto _refuse_tmux()
{
  return ryx::run<"InsideTmux">([]() -> ryx::Result<void, std::error_code> {
           const char* const tmux = std::getenv("TMUX");
           if (tmux != nullptr && *tmux != '\0') {
             return ryx::err(std::make_error_code(std::errc::not_supported));
           }
           return ryx::ok();
         })
      .msg<"can't draw inside tmux, open a Kitty window">();
}

auto _take_terminal(Terminal& terminal)
{
  return ryx::run<"TerminalUnavailable">([&terminal] { return terminal.open(); })
      .msg<"can't take over the terminal">();
}

auto _require_pictures(const Terminal& terminal)
{
  return ryx::run<"PicturesUnsupported">(
             [&terminal]() -> ryx::Result<void, std::error_code> {
               const auto [width, height] = terminal.size();
               if (width == 0 || height == 0) {
                 return ryx::err(std::make_error_code(std::errc::not_supported));
               }
               return ryx::ok();
             })
      .msg<"can't show pictures here, open Kitty">();
}

auto _open(Scene& scene, Terminal& terminal)
{
  return _open_gpu(scene)
      .next(_refuse_tmux)
      .next([&terminal] { return _take_terminal(terminal); })
      .next([&terminal] { return _require_pictures(terminal); });
}
}

RunOutcome run()
{
  Scene scene;
  Terminal terminal;
  return diagnose(load_flavor(settings_folder())).and_then([&](Theme theme) {
    return diagnose(_open(scene, terminal)).and_then([&] {
      return show({.scene = scene, .terminal = terminal}, std::move(theme));
    });
  });
}
}
