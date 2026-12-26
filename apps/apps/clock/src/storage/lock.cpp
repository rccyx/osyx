#include "storage/lock.hpp"

#include <cerrno>
#include <fcntl.h>
#include <filesystem>
#include <ryx/result.hpp>
#include <sys/file.h>
#include <sys/stat.h>
#include <system_error>
#include <unistd.h>

namespace clock_app {
namespace {
ryx::Result<bool, std::error_code> _lock(int fd, bool blocking)
{
  int result{};
  do {
    result = flock(fd, blocking ? LOCK_EX : (LOCK_EX | LOCK_NB));
  } while (result != 0 && errno == EINTR);
  if (result == 0) {
    return ryx::ok(true);
  }
  if (!blocking && errno == EWOULDBLOCK) {
    return ryx::ok(false);
  }
  return ryx::err(std::error_code(errno, std::generic_category()));
}
}

Lock::Lock(const std::filesystem::path& directory)
    : _file(directory / ".instance.lock")
{
}

Lock::~Lock()
{
  if (_fd >= 0) {
    (void)close(_fd);
  }
}

ryx::Result<bool, std::error_code> Lock::acquire(bool blocking)
{
  if (_fd < 0) {
    _fd = open(_file.c_str(), O_RDWR | O_CREAT | O_NOFOLLOW | O_CLOEXEC, 0600);
  }
  if (_fd < 0) {
    return ryx::err(std::error_code(errno, std::generic_category()));
  }
  struct stat info{};
  if (fstat(_fd, &info) != 0) {
    return ryx::err(std::error_code(errno, std::generic_category()));
  }
  if (!S_ISREG(info.st_mode) || info.st_uid != getuid()) {
    return ryx::err(std::make_error_code(std::errc::permission_denied));
  }
  return _lock(_fd, blocking);
}

ryx::Result<void, std::error_code> Lock::release() const
{
  if (flock(_fd, LOCK_UN) != 0) {
    return ryx::err(std::error_code(errno, std::generic_category()));
  }
  return ryx::ok();
}
}
