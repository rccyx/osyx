#include "app/app.hpp"
#include "errors/log.hpp"

#include <cstdlib>
#include <format>
#include <string>

int main()
{
  const auto outcome = plate::run();
  if (outcome) {
    return EXIT_SUCCESS;
  }
  const auto& [message, path, cause] = outcome.error();
  const auto where = path ? std::format(" [{}]", path->string()) : std::string{};
  osyx::errors::report("plate", std::format("{}{}: {}", message, where, cause));
  return EXIT_FAILURE;
}
