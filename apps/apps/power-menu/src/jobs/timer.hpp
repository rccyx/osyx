#ifndef POWER_JOBS_TIMER_HPP
#define POWER_JOBS_TIMER_HPP

#include "jobs/plan.hpp"

#include <QString>
#include <ryx/result.hpp>

namespace power::jobs {

[[nodiscard]] ryx::Result<void, QString> start_timer(const Plan& plan);
void stop_timer(const QString& id);

}

#endif
