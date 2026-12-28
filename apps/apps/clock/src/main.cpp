#include "app/app.hpp"
#include "errors/log.hpp"

#include <cstdlib>
#include <format>
#include <string>
#include <string_view>

namespace {
int _exit_status(const clock_app::RunOutcome& outcome)
{
  if (outcome) {
    return EXIT_SUCCESS;
  }

  const auto& [tag, message, cause, path] = outcome.error();
  const auto where = path ? std::format(" [{}]", path->string()) : std::string{};
  osyx::errors::report("clock",
                       std::format("{}: {}{}: {} ({} {})", tag, message, where,
                                   cause.message(), cause.category().name(),
                                   cause.value()));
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
  osyx::errors::report("clock", "this application takes no arguments");
  return EXIT_FAILURE;
}
