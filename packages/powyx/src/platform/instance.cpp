#include "platform/instance.hpp"

#include <QStandardPaths>
#include <QString>
#include <cerrno>
#include <fcntl.h>
#include <sys/file.h>
#include <sys/stat.h>
#include <system_error>
#include <unistd.h>
#include <utility>

namespace platform {

namespace {

yx::Error _lock_error(const std::filesystem::path& path, int code)
{
  return {
      .code = yx::ErrorCode::instance_lock,
      .message = "cannot acquire powyx instance lock",
      .detail = path.string() + ": " + std::generic_category().message(code),
  };
}

} // namespace

Instance::Instance(int fd)
    : _fd(fd)
{
}

Instance::Instance(Instance&& other) noexcept
    : _fd(std::exchange(other._fd, -1))
{
}

Instance::~Instance()
{
  if (_fd >= 0) {
    // the lock file must remain linked so concurrent opens always address the same inode.
    close(_fd);
  }
}

yx::Result<std::optional<Instance>> Instance::acquire(const std::filesystem::path& path)
{
  const int fd = open(path.c_str(), O_CREAT | O_RDWR | O_CLOEXEC | O_NOFOLLOW | O_NONBLOCK, 0600);
  if (fd < 0) {
    return std::unexpected(_lock_error(path, errno));
  }

  Instance instance(fd);
  struct stat info{};
  if (fstat(fd, &info) < 0) {
    return std::unexpected(_lock_error(path, errno));
  }
  if (!S_ISREG(info.st_mode) || info.st_uid != getuid() || info.st_nlink != 1) {
    return std::unexpected(_lock_error(path, EPERM));
  }

  if (flock(fd, LOCK_EX | LOCK_NB) == 0) {
    return std::optional<Instance>(std::move(instance));
  }
  if (errno == EWOULDBLOCK || errno == EAGAIN) {
    return std::optional<Instance>{};
  }
  return std::unexpected(_lock_error(path, errno));
}

yx::Result<std::filesystem::path> instance_path()
{
  const auto directory = QStandardPaths::writableLocation(QStandardPaths::RuntimeLocation);
  if (directory.isEmpty()) {
    return std::unexpected(yx::Error{
        .code = yx::ErrorCode::runtime_directory,
        .message = "cannot locate a private runtime directory",
        .detail = "XDG_RUNTIME_DIR",
    });
  }

  return std::filesystem::path(directory.toStdString()) /
         ("powyx-" + std::to_string(getuid()) + ".lock");
}

} // namespace platform
