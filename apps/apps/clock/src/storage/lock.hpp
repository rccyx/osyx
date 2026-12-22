#ifndef CLOCK_STORAGE_LOCK_HPP
#define CLOCK_STORAGE_LOCK_HPP

#include <filesystem>
#include <ryx/result.hpp>
#include <system_error>

namespace clock_app {
class Lock final
{
private:
  int _fd{-1};
  std::filesystem::path _file;

public:
  explicit Lock(const std::filesystem::path& directory);
  ~Lock();
  Lock(const Lock&) = delete;
  Lock& operator=(const Lock&) = delete;
  Lock(Lock&&) = delete;
  Lock& operator=(Lock&&) = delete;
  [[nodiscard]] ryx::Result<bool, std::error_code> acquire(bool blocking);
  [[nodiscard]] ryx::Result<void, std::error_code> release() const;
};
}

#endif
