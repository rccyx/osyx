#ifndef POWYX_JOBS_TIMER_HPP
#define POWYX_JOBS_TIMER_HPP

#include "jobs/store.hpp"

namespace jobs {

[[nodiscard]] yx::Result<void> start_timer(const Plan& plan);
void stop_timer(const QString& id);

} // namespace jobs

#endif
