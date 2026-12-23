#include "retry/pauses.hpp"

#include "harness/check.hpp"

#include <chrono>
#include <optional>

using std::chrono::seconds;

int main()
{
  osyx::Pauses pauses;
  check(pauses.next() == seconds{15});
  check(pauses.next() == seconds{30});
  check(pauses.next() == std::nullopt);
  check(pauses.next() == seconds{15});
}
