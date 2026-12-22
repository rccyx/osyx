#include "machine/load.hpp"

#include <algorithm>
#include <charconv>
#include <cmath>
#include <cstddef>
#include <cstdint>
#include <fstream>
#include <iterator>
#include <span>
#include <string>
#include <string_view>
#include <system_error>
#include <utility>
#include <vector>

namespace plate {
namespace {
constexpr double SAMPLE_SECONDS = 0.6;
constexpr double FOLLOW_SPEED = 2.6;
constexpr int IDLE_FIELD = 3;
constexpr int WAIT_FIELD = 4;
constexpr int LAST_FIELD = 7;

Ticks _read_line(std::string_view line)
{
  Ticks ticks;
  line.remove_prefix(std::min(line.find(' '), line.size()));
  for (int field = 0; field <= LAST_FIELD; ++field) {
    line.remove_prefix(std::min(line.find_first_not_of(' '), line.size()));
    std::uint64_t value = 0;
    const auto parsed =
        std::from_chars(line.data(), line.data() + line.size(), value);
    if (parsed.ec != std::errc{}) {
      break;
    }
    line.remove_prefix(static_cast<std::size_t>(parsed.ptr - line.data()));
    ticks.total += value;
    ticks.busy += field == IDLE_FIELD || field == WAIT_FIELD ? 0 : value;
  }
  return ticks;
}

bool _moved_on(const Ticks& before, const Ticks& after)
{
  return after.total > before.total && after.busy >= before.busy;
}

float _busy_share(const Ticks& before, const Ticks& after)
{
  return static_cast<float>(after.busy - before.busy) /
         static_cast<float>(after.total - before.total);
}
}

std::vector<Ticks> parse_ticks(std::string_view stat)
{
  std::vector<Ticks> ticks;
  while (!stat.empty()) {
    const auto end = std::min(stat.find('\n'), stat.size());
    const auto line = stat.substr(0, end);
    if (line.size() > 3 && line.starts_with("cpu") && line.at(3) != ' ') {
      ticks.push_back(_read_line(line));
    }
    stat.remove_prefix(std::min(end + 1, stat.size()));
  }
  return ticks;
}

void Load::_sample()
{
  std::ifstream file("/proc/stat");
  const std::string text(std::istreambuf_iterator<char>{file}, {});
  auto ticks = parse_ticks(text);
  _targets.resize(ticks.size());
  _levels.resize(ticks.size());
  const auto comparable = _ticks.size() == ticks.size() ? ticks.size() : 0;
  for (std::size_t index = 0; index < comparable; ++index) {
    const auto& before = _ticks.at(index);
    const auto& after = ticks.at(index);
    if (_moved_on(before, after)) {
      _targets.at(index) = _busy_share(before, after);
    }
  }
  _ticks = std::move(ticks);
}

void Load::update(double seconds)
{
  if (_sampled_at < 0.0 || seconds - _sampled_at >= SAMPLE_SECONDS) {
    _sample();
    _sampled_at = seconds;
  }
  const auto step =
      static_cast<float>(1.0 - std::exp((_moved_at - seconds) * FOLLOW_SPEED));
  for (std::size_t index = 0; index < _levels.size(); ++index) {
    _levels.at(index) += (_targets.at(index) - _levels.at(index)) * step;
  }
  _moved_at = seconds;
}

std::span<const float> Load::levels() const
{
  return _levels;
}
}
