#ifndef POWYX_APP_APP_HPP
#define POWYX_APP_APP_HPP

#include "error.hpp"

namespace app {

[[nodiscard]] yx::Result<int> run(int argc, char** argv);

} // namespace app

#endif // POWYX_APP_APP_HPP
