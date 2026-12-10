#ifndef POWYX_ERROR_HPP
#define POWYX_ERROR_HPP

#include <cstdint>
#include <expected>
#include <string>

namespace yx {

enum class ErrorCode : std::uint8_t
{
  arguments,
  config_read,
  config_value,
  runtime_directory,
  instance_lock,
  action_exec,
  display,
  deferred,
};

struct Error
{
  ErrorCode code;
  std::string message;
  std::string detail;
};

template <typename T> using Result = std::expected<T, Error>;

} // namespace yx

#endif // POWYX_ERROR_HPP
