#ifndef CLOCK_APP_INPUT_HPP
#define CLOCK_APP_INPUT_HPP

#include "ui/ui.hpp"

#include <functional>

namespace clock_app {
class Input final
{
private:
  std::reference_wrapper<const Renderer> _renderer;

public:
  explicit Input(const Renderer& renderer);
  [[nodiscard]] std::optional<Command> command(const Snapshot& state,
                                               const Event& event) const;
};
}

#endif
