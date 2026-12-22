#include "terminal/memory.hpp"

#include <cerrno>
#include <cstddef>
#include <cstdlib>
#include <expected>
#include <fcntl.h>
#include <ryx/result.hpp>
#include <span>
#include <string>
#include <sys/mman.h>
#include <sys/types.h>
#include <system_error>
#include <unistd.h>

namespace plate {
namespace {
std::unexpected<std::error_code> _failed()
{
  return ryx::err(std::error_code(errno, std::generic_category()));
}

ryx::Result<std::span<std::byte>, std::error_code> _map(int file,
                                                        std::size_t bytes)
{
  if (::ftruncate(file, static_cast<off_t>(bytes)) < 0) {
    return _failed();
  }
  void* const mapped =
      ::mmap(nullptr, bytes, PROT_READ | PROT_WRITE, MAP_SHARED, file, 0);
  if (mapped == MAP_FAILED) {
    return _failed();
  }
  return ryx::ok(std::span(static_cast<std::byte*>(mapped), bytes));
}
}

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
  if (file < 0) {
    return _failed();
  }
  const auto mapped = _map(file, bytes);
  ::close(file);
  if (!mapped) {
    static_cast<void>(::unlink(_path.c_str()));
    return ryx::err(mapped.error());
  }
  _pixels = *mapped;
  return ryx::ok(_pixels);
}

const std::string& Memory::path() const
{
  return _path;
}
}
