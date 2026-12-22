#ifndef PLATE_MACHINE_LOAD_HPP
#define PLATE_MACHINE_LOAD_HPP

#include <cstdint>
#include <span>
#include <string_view>
#include <vector>

namespace plate {
struct Ticks
{
  std::uint64_t busy{};
  std::uint64_t total{};
};

[[nodiscard]] std::vector<Ticks> parse_ticks(std::string_view stat);

class Load final
{
private:
  std::vector<Ticks> _ticks;
  std::vector<float> _targets;
  std::vector<float> _levels;
  double _sampled_at{-1.0};
  double _moved_at{};

  void _sample();

public:
  void update(double seconds);
  [[nodiscard]] std::span<const float> levels() const;
};
}

#endif
