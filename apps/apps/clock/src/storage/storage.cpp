#include "storage/storage.hpp"

#include "storage/lock.hpp"
#include "storage/session.hpp"
#include "storage/stamp.hpp"

#include <cerrno>
#include <chrono>
#include <cstdlib>
#include <filesystem>
#include <optional>
#include <ryx/result.hpp>
#include <sys/stat.h>
#include <system_error>
#include <thread>
#include <unistd.h>
#include <utility>

namespace clock_app {
namespace {
std::filesystem::path _state_home()
{
  const auto* xdg = std::getenv("XDG_STATE_HOME");
  if (xdg != nullptr && *xdg == '/') {
    return xdg;
  }
  const auto* home = std::getenv("HOME");
  if (home != nullptr && *home == '/') {
    return std::filesystem::path(home) / ".local/state";
  }
  return {};
}
}

ryx::Result<std::filesystem::path, std::error_code> state_directory()
{
  const auto base = _state_home();
  if (base.empty()) {
    return ryx::err(std::make_error_code(std::errc::no_such_file_or_directory));
  }
  std::error_code error;
  std::filesystem::create_directories(base / "osyx", error);
  if (error) {
    return ryx::err(error);
  }
  auto directory = base / "osyx/clock";
  if (mkdir(directory.c_str(), 0700) != 0 && errno != EEXIST) {
    return ryx::err(std::error_code(errno, std::generic_category()));
  }
  struct stat info{};
  if (lstat(directory.c_str(), &info) != 0) {
    return ryx::err(std::error_code(errno, std::generic_category()));
  }
  if (!S_ISDIR(info.st_mode) || info.st_uid != getuid() ||
      (info.st_mode & 077U) != 0U)
  {
    return ryx::err(std::make_error_code(std::errc::permission_denied));
  }
  return ryx::ok(std::move(directory));
}

ryx::Result<std::optional<std::filesystem::path>, std::error_code>
saved_session(const std::filesystem::path& directory)
{
  std::error_code error;
  const bool exists = std::filesystem::exists(directory / "clock.db", error);
  if (error) {
    return ryx::err(error);
  }
  return ryx::ok(exists ? std::optional{directory} : std::nullopt);
}

ryx::Result<void, std::error_code>
Store::open(const std::filesystem::path& directory, StoreAccess access)
{
  if (_lock) {
    return ryx::err(std::make_error_code(std::errc::device_or_resource_busy));
  }

  auto opened = _take_lock(_lock.emplace(directory), access).and_then([&] {
    return _database.open(directory / "clock.db");
  });
  if (!opened) {
    _lock.reset();
  }
  return opened;
}

ryx::Result<Session, std::error_code> Store::load(const Stamp& now) const
{
  return _database.load(now);
}

ryx::Result<void, std::error_code> Store::_take_lock(Lock& lock,
                                                     StoreAccess access)
{
  using namespace std::chrono_literals;
  auto held = lock.acquire(access == StoreAccess::worker);
  for (int attempt = 0; held && !*held && attempt < 10; ++attempt) {
    std::this_thread::sleep_for(20ms);
    held = lock.acquire(false);
  }
  return held.and_then([](bool acquired) -> ryx::Result<void, std::error_code> {
    if (!acquired) {
      return ryx::err(std::make_error_code(std::errc::device_or_resource_busy));
    }
    return ryx::ok();
  });
}
}
