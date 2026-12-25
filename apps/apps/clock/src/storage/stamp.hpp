#ifndef CLOCK_STORAGE_STAMP_HPP
#define CLOCK_STORAGE_STAMP_HPP

#include "model/model.hpp"

#include <ryx/result.hpp>
#include <string>
#include <system_error>

namespace clock_app {
struct Stamp
{
  Milliseconds boot{};
  Milliseconds wall{};
  std::string boot_id;
};

[[nodiscard]] ryx::Result<Stamp, std::error_code> clock_stamp();
[[nodiscard]] Milliseconds time_away(const Stamp& saved, const Stamp& now);
}

#endif
