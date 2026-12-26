#ifndef OSYX_PAUSES_HPP
#define OSYX_PAUSES_HPP

#include <chrono>
#include <cstddef>
#include <optional>

namespace osyx {

class Pauses
{
private:
  std::size_t _taken = 0;

public:
  [[nodiscard]] std::optional<std::chrono::seconds> next();
};

}

#endif
