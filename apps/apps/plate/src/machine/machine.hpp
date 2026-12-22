#ifndef PLATE_MACHINE_MACHINE_HPP
#define PLATE_MACHINE_MACHINE_HPP

#include <cstdint>
#include <string>
#include <string_view>

namespace plate {
struct Usage
{
  std::uint64_t used{};
  std::uint64_t total{};
  friend bool operator==(const Usage&, const Usage&) = default;
};

struct Processor
{
  std::string name;
  std::string generation;
  friend bool operator==(const Processor&, const Processor&) = default;
};

struct Graphics
{
  std::string name;
  Usage usage;
  std::string size;
  friend bool operator==(const Graphics&, const Graphics&) = default;
};

struct Machine
{
  std::string system;
  std::string codename;
  std::string version;
  Processor processor;
  std::string cores;
  Graphics graphics;
  Usage memory;
  Usage storage;
  std::string memory_type;
  std::string drive;
  friend bool operator==(const Machine&, const Machine&) = default;
};

[[nodiscard]] Machine read_machine();
void refresh(Machine& machine);
[[nodiscard]] Graphics read_graphics();
[[nodiscard]] Processor name_processor(std::string_view model);
[[nodiscard]] std::string name_graphics(std::string_view renderer);
[[nodiscard]] std::uint64_t installed_memory(std::uint64_t kibibytes);
}

#endif
