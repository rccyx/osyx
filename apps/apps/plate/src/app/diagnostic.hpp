#ifndef PLATE_APP_DIAGNOSTIC_HPP
#define PLATE_APP_DIAGNOSTIC_HPP

#include "app/app.hpp"

#include <optional>
#include <ryx/ryx.hpp>
#include <string>
#include <tuple>
#include <utility>
#include <variant>

namespace plate {
[[nodiscard]] Diagnostic _diagnostic(auto& failure)
{
  Diagnostic diagnostic{.message = std::string(failure.msg()),
                        .path = std::nullopt,
                        .cause = failure.cause.message()};
  std::apply([&diagnostic](
                 auto&... paths) { ((diagnostic.path = std::move(paths)), ...); },
             failure.ctx);
  return diagnostic;
}

[[nodiscard]] auto diagnose(auto chain)
{
  ryx::Result outcome = std::move(chain);
  return std::move(outcome).transform_error([](auto failures) {
    return std::visit([](auto& failure) { return _diagnostic(failure); },
                      failures);
  });
}
}

#endif
