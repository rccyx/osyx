#ifndef PLATE_TERMINAL_INPUT_HPP
#define PLATE_TERMINAL_INPUT_HPP

#include <cstdint>
#include <string>
#include <string_view>
#include <vector>

namespace plate {
enum class Event : std::uint8_t
{
  quit,
  resize,
  shown,
  refused,
  settled
};

class Input final
{
private:
  std::string _pending;

public:
  void feed(std::string_view bytes, std::vector<Event>& events);
};
}

#endif
