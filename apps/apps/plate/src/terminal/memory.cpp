#include "terminal/memory.hpp"

#include <cerrno>
#include <cstddef>
#include <cstdlib>
#include <fcntl.h>
#include <ryx/result.hpp>
#include <span>
#include <string>
#include <sys/mman.h>
#include <sys/types.h>
#include <system_error>
#include <unistd.h>

namespace plate {
Memory::~Memory()
{
  _release();
}

void Memory::_release()
{
  if (!_pixels.empty()) {
    ::munmap(_pixels.data(), _pixels.size());
    static_cast<void>(::unlink(_path.c_str()));
  }
  _pixels = {};
}

ryx::Result<std::span<std::byte>, std::error_code> Memory::hold(std::size_t bytes)
{
  if (_pixels.size() == bytes) {
    return ryx::ok(_pixels);
  }
  _release();
  _path = "/dev/shm/osyx-plate-XXXXXX";
  const int file = ::mkostemp(_path.data(), O_CLOEXEC);
  void* mapped = MAP_FAILED;
  if (file >= 0 && ::ftruncate(file, static_cast<off_t>(bytes)) == 0) {
    mapped = ::mmap(nullptr, bytes, PROT_READ | PROT_WRITE, MAP_SHARED, file, 0);
  }
  const std::error_code failure(errno, std::generic_category());
  if (file >= 0) {
    ::close(file);
  }
  if (mapped == MAP_FAILED) {
    static_cast<void>(::unlink(_path.c_str()));
    return ryx::err(failure);
  }
  _pixels = {static_cast<std::byte*>(mapped), bytes};
  return ryx::ok(_pixels);
}

const std::string& Memory::path() const
{
  return _path;
}
}
