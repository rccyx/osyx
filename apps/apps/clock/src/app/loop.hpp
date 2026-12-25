#ifndef CLOCK_APP_LOOP_HPP
#define CLOCK_APP_LOOP_HPP

#include "storage/storage.hpp"
#include "terminal/terminal.hpp"

namespace clock_app {
[[nodiscard]] ryx::Result<void, std::error_code> run_loop(Terminal& terminal,
                                                          Session& session);
}
#endif
