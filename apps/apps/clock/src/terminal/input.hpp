#ifndef CLOCK_TERMINAL_INPUT_HPP
#define CLOCK_TERMINAL_INPUT_HPP

#include "terminal/terminal.hpp"

#include <string>
#include <string_view>

namespace clock_app::terminal {

class Input final
{
private:
  std::string _pending;

public:
  void feed(std::string_view data, std::vector<Event>& events);
  void expire(std::vector<Event>& events);
  [[nodiscard]] bool pending() const noexcept;
};

}

#endif
