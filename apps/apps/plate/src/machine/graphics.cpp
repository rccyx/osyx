#include "machine/machine.hpp"

#include <algorithm>
#include <cstdint>
#include <epoxy/gl.h>
#include <filesystem>
#include <format>
#include <fstream>
#include <string>
#include <string_view>
#include <system_error>

namespace plate {
namespace {
constexpr std::uint64_t MEBIBYTE_IN_KIB = 1024;
constexpr std::uint64_t GIBIBYTE_IN_KIB = 1024ULL * 1024ULL;

std::string_view _renderer()
{
  const auto* const name = glGetString(GL_RENDERER);
  return name == nullptr ? std::string_view{}
                         : reinterpret_cast<const char*>(name);
}

std::uint64_t _kibibytes(GLenum kind)
{
  GLint value = 0;
  glGetIntegerv(kind, &value);
  return value > 0 ? static_cast<std::uint64_t>(value) : 0;
}

Usage _memory()
{
  if (!epoxy_has_gl_extension("GL_NVX_gpu_memory_info")) {
    return {};
  }
  const auto total = _kibibytes(GL_GPU_MEMORY_INFO_DEDICATED_VIDMEM_NVX);
  const auto free = _kibibytes(GL_GPU_MEMORY_INFO_CURRENT_AVAILABLE_VIDMEM_NVX);
  return {.used = (total - std::min(free, total)) / MEBIBYTE_IN_KIB,
          .total = total / MEBIBYTE_IN_KIB};
}

std::uint64_t _number(const std::filesystem::path& path)
{
  std::ifstream file(path);
  std::uint64_t value = 0;
  file >> value;
  return value;
}

Usage _speed()
{
  std::error_code error;
  const std::filesystem::directory_iterator cards("/sys/class/drm", error);
  for (const auto& card : cards) {
    const auto newer = card.path() / "device/tile0/gt0/freq0";
    for (const Usage speed :
         {
             Usage{.used = _number(card.path() / "gt_cur_freq_mhz"),
                   .total = _number(card.path() / "gt_RP0_freq_mhz")},
             Usage{.used = _number(newer / "cur_freq"),
                   .total = _number(newer / "rp0_freq")             }
    })
    {
      if (speed.total > 0) {
        return speed;
      }
    }
  }
  return {};
}

std::string _memory_size(std::uint64_t mebibytes)
{
  const auto kibibytes = mebibytes * MEBIBYTE_IN_KIB;
  return kibibytes < GIBIBYTE_IN_KIB
             ? std::format("{} MB", mebibytes)
             : std::format("{} GB",
                           (kibibytes + (GIBIBYTE_IN_KIB / 2)) / GIBIBYTE_IN_KIB);
}
}

Graphics read_graphics()
{
  const auto renderer = _renderer();
  const auto name = name_graphics(renderer);
  if (const auto memory = _memory(); memory.total > 0) {
    return {.name = name, .usage = memory, .size = _memory_size(memory.total)};
  }
  if (!renderer.contains("Intel")) {
    return {};
  }
  const auto speed = _speed();
  return {.name = name,
          .usage = speed,
          .size = std::format("{:.3g} GHz",
                              static_cast<double>(speed.total) / 1000.0)};
}
}
