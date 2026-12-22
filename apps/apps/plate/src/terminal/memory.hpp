#ifndef PLATE_TERMINAL_MEMORY_HPP
#define PLATE_TERMINAL_MEMORY_HPP

#include <cstddef>
#include <ryx/result.hpp>
#include <span>
#include <string>
#include <system_error>

namespace plate {
class Memory final
{
private:
  std::string _path;
  std::span<std::byte> _pixels;

  void _release();

public:
  Memory() = default;
  Memory(const Memory&) = delete;
  Memory& operator=(const Memory&) = delete;
  Memory(Memory&&) = delete;
  Memory& operator=(Memory&&) = delete;
  ~Memory();

  [[nodiscard]] ryx::Result<std::span<std::byte>, std::error_code>
  hold(std::size_t bytes);
  [[nodiscard]] const std::string& path() const;
};
}

#endif
