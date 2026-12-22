#include "app/app.hpp"

#include <cstdio>
#include <cstdlib>
#include <print>

int main()
{
  const auto outcome = plate::run();
  if (outcome) {
    return EXIT_SUCCESS;
  }
  const auto& [message, path, cause] = outcome.error();
  std::print(stderr, "plate: {}", message);
  if (path) {
    std::print(stderr, " [{}]", path->string());
  }
  std::println(stderr, ": {}", cause);
  return EXIT_FAILURE;
}
