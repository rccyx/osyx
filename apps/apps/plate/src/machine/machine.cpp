#include "machine/machine.hpp"

#include <cstdint>
#include <filesystem>
#include <format>
#include <fstream>
#include <set>
#include <string>
#include <string_view>
#include <sys/statvfs.h>
#include <system_error>
#include <thread>
#include <utility>

namespace plate {
namespace {
constexpr std::uint64_t GIGABYTE = 1'000'000'000;
constexpr std::uint64_t GIBIBYTE_IN_KIB = 1024ULL * 1024ULL;

std::string _value(const std::filesystem::path& path, std::string_view key)
{
  std::ifstream file(path);
  std::string line;
  while (std::getline(file, line)) {
    const auto mark = line.find_first_of("=:");
    if (!line.starts_with(key) || mark == std::string::npos) {
      continue;
    }
    const auto name = line.substr(0, mark);
    if (name.substr(0, name.find_last_not_of(" \t") + 1) != key) {
      continue;
    }
    const auto start = line.find_first_not_of(" \t\"", mark + 1);
    const auto end = line.find_last_not_of(" \t\"");
    return start == std::string::npos ? std::string{}
                                      : line.substr(start, end - start + 1);
  }
  return {};
}

std::string _first_line(const std::filesystem::path& path)
{
  std::ifstream file(path);
  std::string line;
  std::getline(file, line);
  return line;
}

std::string _codename()
{
  auto name = _value("/etc/os-release", "VERSION_CODENAME");
  if (!name.empty() && name.front() >= 'a' && name.front() <= 'z') {
    name.front() = static_cast<char>(name.front() - 'a' + 'A');
  }
  return name;
}

std::string _cores()
{
  std::set<std::string> cores;
  std::error_code error;
  const std::filesystem::directory_iterator folder("/sys/devices/system/cpu",
                                                   error);
  for (const auto& entry : folder) {
    auto siblings = _first_line(entry.path() / "topology/thread_siblings_list");
    if (!siblings.empty()) {
      cores.insert(std::move(siblings));
    }
  }
  const auto threads = std::thread::hardware_concurrency();
  return cores.empty()
             ? std::format("{} threads", threads)
             : std::format("{} cores, {} threads", cores.size(), threads);
}

Usage _memory()
{
  std::ifstream file("/proc/meminfo");
  std::uint64_t total = 0;
  std::uint64_t available = 0;
  std::uint64_t kibibytes = 0;
  std::string key;
  std::string unit;
  while (available == 0 && file >> key >> kibibytes && std::getline(file, unit)) {
    if (key == "MemTotal:") {
      total = kibibytes;
    }
    else if (key == "MemAvailable:") {
      available = kibibytes;
    }
  }
  return {.used = (total - available + (GIBIBYTE_IN_KIB / 2)) / GIBIBYTE_IN_KIB,
          .total = installed_memory(total)};
}

Usage _storage()
{
  struct statvfs disk{};
  if (::statvfs("/", &disk) != 0) {
    return {};
  }
  const auto total = disk.f_blocks * disk.f_frsize;
  const auto free = disk.f_bfree * disk.f_frsize;
  return {.used = (total - free) / GIGABYTE, .total = total / GIGABYTE};
}

std::string _drive()
{
  std::ifstream mounts("/proc/self/mounts");
  std::string device;
  std::string folder;
  std::string rest;
  while (mounts >> device >> folder && std::getline(mounts, rest) && folder != "/")
  {
  }
  std::error_code error;
  const auto source = std::filesystem::canonical(device, error);
  auto block = std::filesystem::path("/sys/class/block") / source.filename();
  for (int depth = 0; depth < 8; ++depth) {
    const std::filesystem::directory_iterator below(block / "slaves", error);
    if (error || below == std::filesystem::directory_iterator{}) {
      break;
    }
    block = std::filesystem::path("/sys/class/block") / below->path().filename();
  }
  auto disk = std::filesystem::canonical(block, error);
  if (std::filesystem::exists(disk / "partition", error)) {
    disk = disk.parent_path();
  }
  const auto spins = _first_line(disk / "queue/rotational");
  return spins == "1" ? "HDD" : "SSD";
}

std::string _memory_type()
{
  std::ifstream file("/run/udev/data/+dmi:id");
  std::string line;
  while (std::getline(file, line)) {
    const auto mark = line.find("_TYPE=");
    if (line.starts_with("E:MEMORY_DEVICE_") && mark != std::string::npos &&
        line.contains("DDR"))
    {
      return line.substr(mark + 6);
    }
  }
  return "RAM";
}
}

Machine read_machine()
{
  return {.system = _value("/etc/os-release", "NAME"),
          .codename = _codename(),
          .version = _value("/etc/os-release", "VERSION_ID"),
          .processor = name_processor(_value("/proc/cpuinfo", "model name")),
          .cores = _cores(),
          .graphics = read_graphics(),
          .memory = _memory(),
          .storage = _storage(),
          .memory_type = _memory_type(),
          .drive = _drive()};
}

void refresh(Machine& machine)
{
  machine.graphics = read_graphics();
  machine.memory = _memory();
  machine.storage = _storage();
}
}
