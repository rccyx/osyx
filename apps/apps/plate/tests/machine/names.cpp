#include "harness/check.hpp"
#include "machine/machine.hpp"

#include <array>
#include <string_view>

namespace {
struct Case
{
  std::string_view reported;
  std::string_view name;
  std::string_view generation;
};

void names_every_case(const auto& cases)
{
  for (const auto& [reported, name, generation] : cases) {
    const auto processor = plate::name_processor(reported);
    check_equal(processor.name, name);
    check_equal(processor.generation, generation);
  }
}

void intel_core_is_named_by_generation()
{
  names_every_case(std::array{
      Case{.reported = "Intel(R) Core(TM) i5-750 CPU @ 2.67GHz",
           .name = "Intel i5",
           .generation = "1st generation" },
      Case{.reported = "Intel(R) Core(TM) i7 CPU 860 @ 2.80GHz",
           .name = "Intel i7",
           .generation = "1st generation" },
      Case{.reported = "Intel(R) Core(TM) i5-2500K CPU @ 3.30GHz",
           .name = "Intel i5",
           .generation = "2nd generation" },
      Case{.reported = "Intel(R) Core(TM) i5-8250U CPU @ 1.60GHz",
           .name = "Intel i5",
           .generation = "8th generation" },
      Case{.reported = "Intel(R) Core(TM) i7-1065G7 CPU @ 1.30GHz",
           .name = "Intel i7",
           .generation = "10th generation"},
      Case{.reported = "Intel(R) Core(TM) i9-10900K CPU @ 3.70GHz",
           .name = "Intel i9",
           .generation = "10th generation"},
      Case{.reported = "11th Gen Intel(R) Core(TM) i5-1135G7 @ 2.40GHz",
           .name = "Intel i5",
           .generation = "11th generation"},
      Case{.reported = "12th Gen Intel(R) Core(TM) i7-1255U",
           .name = "Intel i7",
           .generation = "12th generation"},
      Case{.reported = "Intel(R) Core(TM) i9-14900HX",
           .name = "Intel i9",
           .generation = "14th generation"}
  });
}

void intel_ultra_is_named_by_series()
{
  names_every_case(std::array{
      Case{.reported = "Intel(R) Core(TM) Ultra 7 155H",
           .name = "Intel Ultra 7",
           .generation = "Series 1"},
      Case{.reported = "Intel(R) Core(TM) Ultra 9 285K",
           .name = "Intel Ultra 9",
           .generation = "Series 2"},
      Case{.reported = "Intel(R) Core(TM) Ultra X9 388H",
           .name = "Intel Ultra X9",
           .generation = "Series 3"},
      Case{.reported = "Intel(R) Core(TM) 7 150U",
           .name = "Intel 7",
           .generation = "Series 1"}
  });
}

void intel_xeon_loses_its_part_number()
{
  names_every_case(std::array{
      Case{.reported = "Intel(R) Xeon(R) Gold 6248 CPU @ 2.50GHz",
           .name = "Intel Xeon Gold",
           .generation = "2nd generation"},
      Case{.reported = "Intel(R) Xeon(R) Platinum 8488C",
           .name = "Intel Xeon Platinum",
           .generation = "4th generation"},
      Case{.reported = "Intel(R) Xeon(R) CPU E5-2680 v4 @ 2.40GHz",
           .name = "Intel Xeon E5 v4",
           .generation = ""              }
  });
}

void ryzen_is_named_by_series()
{
  names_every_case(std::array{
      Case{.reported = "AMD Ryzen 7 1700 Eight-Core Processor",
           .name = "AMD Ryzen 7",
           .generation = "1000 series"},
      Case{.reported = "AMD Ryzen 5 3500U with Radeon Vega Mobile Gfx",
           .name = "AMD Ryzen 5",
           .generation = "3000 series"},
      Case{.reported = "AMD Ryzen 7 5800X3D 8-Core Processor",
           .name = "AMD Ryzen 7",
           .generation = "5000 series"},
      Case{.reported = "AMD Ryzen 7 PRO 7840U w/ Radeon 780M Graphics",
           .name = "AMD Ryzen 7 PRO",
           .generation = "7000 series"},
      Case{.reported = "AMD Ryzen 9 9950X 16-Core Processor",
           .name = "AMD Ryzen 9",
           .generation = "9000 series"},
      Case{.reported = "AMD Ryzen 7 260 w/ Radeon 780M Graphics",
           .name = "AMD Ryzen 7",
           .generation = "200 series" },
      Case{.reported = "AMD Ryzen AI 9 HX 370 w/ Radeon 890M",
           .name = "AMD Ryzen AI 9",
           .generation = "300 series" },
      Case{.reported = "AMD Ryzen AI MAX+ 395 w/ Radeon 8060S",
           .name = "AMD Ryzen AI MAX+",
           .generation = "300 series" },
      Case{.reported = "AMD Ryzen Z1 Extreme",
           .name = "AMD Ryzen Z1 Extreme",
           .generation = ""           }
  });
}

void large_amd_processors_lose_their_part_number()
{
  names_every_case(std::array{
      Case{.reported = "AMD Ryzen Threadripper PRO 5995WX 64-Cores",
           .name = "AMD Ryzen Threadripper PRO",
           .generation = "5000 series"},
      Case{.reported = "AMD EPYC 7763 64-Core Processor",
           .name = "AMD EPYC",
           .generation = "7000 series"}
  });
}

void unknown_processors_keep_their_name()
{
  names_every_case(std::array{
      Case{.reported = "Intel(R) N100", .name = "Intel N100", .generation = ""},
      Case{.reported = "",              .name = "",           .generation = ""}
  });
}

void graphics_keep_only_the_name_people_use()
{
  struct Card
  {
    std::string_view reported;
    std::string_view name;
  };
  for (const auto& [reported, name] :
       std::array{
           Card{.reported = "Mesa Intel(R) Iris(R) Xe Graphics (ADL GT2)",
                .name = "Intel Iris Xe"                                                       },
           Card{.reported = "Mesa Intel(R) UHD Graphics 620 (KBL GT2)",
                .name = "Intel UHD 620"                                                       },
           Card{.reported = "Mesa Intel(R) Arc(tm) A770 Graphics (DG2)",
                .name = "Intel Arc A770"                                                      },
           Card{.reported = "Mesa Intel(R) Graphics (LNL)",                    .name = "Intel"},
           Card{.reported = "NVIDIA GeForce RTX 4080/PCIe/SSE2",
                .name = "NVIDIA RTX 4080"                                                     },
           Card{.reported = "NVIDIA GeForce RTX 4060 Laptop GPU/PCIe/SSE2",
                .name = "NVIDIA RTX 4060"                                                     },
           Card{.reported = "NVIDIA GeForce 940MX/PCIe/SSE2",
                .name = "NVIDIA GeForce 940MX"                                                },
           Card{.reported = "AMD Radeon RX 7900 XTX (radeonsi, navi31, LLVM)",
                .name = "AMD RX 7900 XTX"                                                     },
           Card{.reported = "AMD Radeon 780M Graphics (radeonsi, phoenix)",
                .name = "AMD Radeon 780M"                                                     }
  })
  {
    check_equal(plate::name_graphics(reported), name);
  }
}

void installed_memory_counts_what_the_kernel_keeps()
{
  check(plate::installed_memory(32'500'000) == 32);
  check(plate::installed_memory(7'900'000) == 8);
}
}

int main()
{
  intel_core_is_named_by_generation();
  intel_ultra_is_named_by_series();
  intel_xeon_loses_its_part_number();
  ryzen_is_named_by_series();
  large_amd_processors_lose_their_part_number();
  unknown_processors_keep_their_name();
  graphics_keep_only_the_name_people_use();
  installed_memory_counts_what_the_kernel_keeps();
}
