#include "app/app.hpp"

#include <cstdio> // IWYU pragma: keep
#include <cstdlib>
#include <print>
#include <string_view>

namespace {
int _exit_status(const clock_app::RunOutcome& outcome)
{
  if (outcome) {
    return EXIT_SUCCESS;
  }

  const auto& [tag, message, cause, path] = outcome.error();
  std::print(stderr, "clock: {}: {}", tag, message);
  if (path) {
    std::print(stderr, " [{}]", path->string());
  }
  std::println(stderr, ": {} ({} {})", cause.message(), cause.category().name(),
               cause.value());
  return EXIT_FAILURE;
}
}

int main(int argc, char** argv)
{
  if (argc == 1) {
    return _exit_status(clock_app::run());
  }
  if (argc == 2 && std::string_view(argv[1]) == "--internal-worker") {
    return _exit_status(clock_app::run_worker());
  }
  std::println(stderr, "clock: this application takes no arguments");
  return EXIT_FAILURE;
}
