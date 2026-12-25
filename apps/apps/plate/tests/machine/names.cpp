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
      Case{"Intel(R) Core(TM) i5-750 CPU @ 2.67GHz",         "Intel i5", "1st generation" },
      Case{"Intel(R) Core(TM) i7 CPU 860 @ 2.80GHz",         "Intel i7", "1st generation" },
      Case{"Intel(R) Core(TM) i5-2500K CPU @ 3.30GHz",       "Intel i5",
           "2nd generation"                                                               },
      Case{"Intel(R) Core(TM) i5-8250U CPU @ 1.60GHz",       "Intel i5",
           "8th generation"                                                               },
      Case{"Intel(R) Core(TM) i7-1065G7 CPU @ 1.30GHz",      "Intel i7",
           "10th generation"                                                              },
      Case{"Intel(R) Core(TM) i9-10900K CPU @ 3.70GHz",      "Intel i9",
           "10th generation"                                                              },
      Case{"11th Gen Intel(R) Core(TM) i5-1135G7 @ 2.40GHz", "Intel i5",
           "11th generation"                                                              },
      Case{"12th Gen Intel(R) Core(TM) i7-1255U",            "Intel i7", "12th generation"},
      Case{"Intel(R) Core(TM) i9-14900HX",                   "Intel i9", "14th generation"}
  });
}

void intel_ultra_is_named_by_series()
{
  names_every_case(std::array{
      Case{"Intel(R) Core(TM) Ultra 7 155H",  "Intel Ultra 7",  "Series 1"},
      Case{"Intel(R) Core(TM) Ultra 9 285K",  "Intel Ultra 9",  "Series 2"},
      Case{"Intel(R) Core(TM) Ultra X9 388H", "Intel Ultra X9", "Series 3"},
      Case{"Intel(R) Core(TM) 7 150U",        "Intel 7",        "Series 1"}
  });
}

void intel_xeon_loses_its_part_number()
{
  names_every_case(std::array{
      Case{"Intel(R) Xeon(R) Gold 6248 CPU @ 2.50GHz",  "Intel Xeon Gold",
           "2nd generation"                                                      },
      Case{"Intel(R) Xeon(R) Platinum 8488C",           "Intel Xeon Platinum",
           "4th generation"                                                      },
      Case{"Intel(R) Xeon(R) CPU E5-2680 v4 @ 2.40GHz", "Intel Xeon E5 v4",    ""}
  });
}

void ryzen_is_named_by_series()
{
  names_every_case(std::array{
      Case{"AMD Ryzen 7 1700 Eight-Core Processor",         "AMD Ryzen 7",          "1000 series"},
      Case{"AMD Ryzen 5 3500U with Radeon Vega Mobile Gfx", "AMD Ryzen 5",
           "3000 series"                                                                         },
      Case{"AMD Ryzen 7 5800X3D 8-Core Processor",          "AMD Ryzen 7",          "5000 series"},
      Case{"AMD Ryzen 7 PRO 7840U w/ Radeon 780M Graphics", "AMD Ryzen 7 PRO",
           "7000 series"                                                                         },
      Case{"AMD Ryzen 9 9950X 16-Core Processor",           "AMD Ryzen 9",          "9000 series"},
      Case{"AMD Ryzen 7 260 w/ Radeon 780M Graphics",       "AMD Ryzen 7",          "200 series" },
      Case{"AMD Ryzen AI 9 HX 370 w/ Radeon 890M",          "AMD Ryzen AI 9",       "300 series" },
      Case{"AMD Ryzen AI MAX+ 395 w/ Radeon 8060S",         "AMD Ryzen AI MAX+",
           "300 series"                                                                          },
      Case{"AMD Ryzen Z1 Extreme",                          "AMD Ryzen Z1 Extreme", ""           }
  });
}

void large_amd_processors_lose_their_part_number()
{
  names_every_case(std::array{
      Case{"AMD Ryzen Threadripper PRO 5995WX 64-Cores",
           "AMD Ryzen Threadripper PRO",                             "5000 series"},
      Case{"AMD EPYC 7763 64-Core Processor",            "AMD EPYC", "7000 series"}
  });
}

void unknown_processors_keep_their_name()
{
  names_every_case(std::array{
      Case{"Intel(R) N100", "Intel N100", ""},
      Case{"",              "",           ""}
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
           Card{"Mesa Intel(R) Iris(R) Xe Graphics (ADL GT2)",     "Intel Iris Xe"       },
           Card{"Mesa Intel(R) UHD Graphics 620 (KBL GT2)",        "Intel UHD 620"       },
           Card{"Mesa Intel(R) Arc(tm) A770 Graphics (DG2)",       "Intel Arc A770"      },
           Card{"Mesa Intel(R) Graphics (LNL)",                    "Intel"               },
           Card{"NVIDIA GeForce RTX 4080/PCIe/SSE2",               "NVIDIA RTX 4080"     },
           Card{"NVIDIA GeForce RTX 4060 Laptop GPU/PCIe/SSE2",    "NVIDIA RTX 4060"     },
           Card{"NVIDIA GeForce 940MX/PCIe/SSE2",                  "NVIDIA GeForce 940MX"},
           Card{"AMD Radeon RX 7900 XTX (radeonsi, navi31, LLVM)",
                "AMD RX 7900 XTX"                                                        },
           Card{"AMD Radeon 780M Graphics (radeonsi, phoenix)",
                "AMD Radeon 780M"                                                        }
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
