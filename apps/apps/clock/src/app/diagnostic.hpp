#ifndef CLOCK_APP_DIAGNOSTIC_HPP
#define CLOCK_APP_DIAGNOSTIC_HPP

#include "app/app.hpp"

#include <filesystem>
#include <optional>
#include <ryx/ryx.hpp>
#include <tuple>
#include <utility>
#include <variant>

namespace clock_app {
[[nodiscard]] Diagnostic _diagnostic(auto& failure)
{
  return std::apply(
      [&failure](auto&... path) -> Diagnostic {
        return {.tag = failure.tag(),
                .message = failure.msg(),
                .cause = failure.cause,
                .path = std::optional<std::filesystem::path>{std::move(path)...}};
      },
      failure.ctx);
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
