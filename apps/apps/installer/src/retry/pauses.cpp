#include "retry/pauses.hpp"

#include <array>
#include <chrono>
#include <optional>

namespace osyx {

namespace {

constexpr std::array<std::chrono::seconds, 2> LENGTHS{std::chrono::seconds{15},
                                                      std::chrono::seconds{30}};

}

std::optional<std::chrono::seconds> Pauses::next()
{
  if (_taken == LENGTHS.size()) {
    _taken = 0;
    return std::nullopt;
  }
  return LENGTHS.at(_taken++);
}

}
