#ifndef CLOCK_UI_UI_HPP
#define CLOCK_UI_UI_HPP

#include "model/model.hpp"
#include "terminal/terminal.hpp"
#include "theme/theme.hpp"

#include <ctime>
#include <memory>
#include <optional>
#include <ryx/result.hpp>
#include <span>
#include <system_error>

namespace clock_app {
struct RenderRequest
{
  Size size;
  Theme theme;
  Snapshot state;
  std::time_t wall_time{};
};

class Renderer final
{
private:
  struct Impl;
  std::unique_ptr<Impl> _impl;

public:
  Renderer();
  ~Renderer();
  Renderer(const Renderer&) = delete;
  Renderer& operator=(const Renderer&) = delete;
  Renderer(Renderer&&) = delete;
  Renderer& operator=(Renderer&&) = delete;
  [[nodiscard]] ryx::Result<std::span<const Placement>, std::error_code>
  render(const RenderRequest& request);
  [[nodiscard]] std::optional<Command> click(int x, int y) const;
  [[nodiscard]] std::optional<Command> scroll(const Event& event) const;
};
}
#endif
