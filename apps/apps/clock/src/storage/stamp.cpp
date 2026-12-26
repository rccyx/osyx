#include "storage/stamp.hpp"

#include "model/snapshot.hpp"

#include <cerrno>
#include <chrono>
#include <ctime>
#include <fstream>
#include <ryx/result.hpp>
#include <string>
#include <system_error>
#include <utility>

namespace clock_app {
namespace {
using namespace std::chrono_literals;

ryx::Result<std::string, std::error_code> _read_boot_id()
{
  std::ifstream file("/proc/sys/kernel/random/boot_id");
  std::string id;
  if (!std::getline(file, id) || id.size() != 36) {
    return ryx::err(std::make_error_code(std::errc::io_error));
  }
  return ryx::ok(std::move(id));
}
}

ryx::Result<Stamp, std::error_code> clock_stamp()
{
  static const auto boot_id = _read_boot_id();
  if (!boot_id) {
    return ryx::err(boot_id.error());
  }
  timespec time{};
  if (clock_gettime(CLOCK_BOOTTIME, &time) != 0) {
    const int reason = errno;
    return ryx::err(std::error_code(reason, std::generic_category()));
  }
  return ryx::ok(Stamp{.boot = std::chrono::seconds(time.tv_sec) +
                               std::chrono::duration_cast<Milliseconds>(
                                   std::chrono::nanoseconds(time.tv_nsec)),
                       .wall = std::chrono::duration_cast<Milliseconds>(
                           std::chrono::system_clock::now().time_since_epoch()),
                       .boot_id = *boot_id});
}

Milliseconds time_away(const Stamp& saved, const Stamp& now)
{
  if (saved.boot_id == now.boot_id && now.boot >= saved.boot) {
    return now.boot - saved.boot;
  }
  if (now.wall < saved.wall) {
    return 24h;
  }
  return now.wall - saved.wall;
}
}
