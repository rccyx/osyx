#ifndef POWYX_PLATFORM_INSTANCE_HPP
#define POWYX_PLATFORM_INSTANCE_HPP

#include "error.hpp"

#include <filesystem>
#include <optional>

namespace platform {

class Instance
{
private:
  int _fd;

  explicit Instance(int fd);

public:
  Instance(const Instance&) = delete;
  Instance& operator=(const Instance&) = delete;
  Instance(Instance&& other) noexcept;
  Instance& operator=(Instance&&) = delete;
  ~Instance();

  [[nodiscard]] static yx::Result<std::optional<Instance>>
  acquire(const std::filesystem::path& path);
};

[[nodiscard]] yx::Result<std::filesystem::path> instance_path();

} // namespace platform

#endif // POWYX_PLATFORM_INSTANCE_HPP
