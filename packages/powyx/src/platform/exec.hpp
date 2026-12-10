#ifndef POWYX_PLATFORM_EXEC_HPP
#define POWYX_PLATFORM_EXEC_HPP

#include "error.hpp"

#include <string>
#include <vector>

namespace platform {

[[nodiscard]] yx::Result<void> exec(std::vector<std::string> command);

} // namespace platform

#endif // POWYX_PLATFORM_EXEC_HPP
