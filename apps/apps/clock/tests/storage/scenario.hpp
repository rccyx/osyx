#ifndef CLOCK_TESTS_STORAGE_SCENARIO_HPP
#define CLOCK_TESTS_STORAGE_SCENARIO_HPP

#include "harness/check.hpp"
#include "storage/storage.hpp"

#include <array>
#include <chrono>
#include <cstdlib>
#include <filesystem>
#include <sqlite3.h>

class Scratch final
{
private:
  std::filesystem::path _path;

public:
  Scratch()
  {
    auto name = std::to_array("/tmp/clock-storage-XXXXXX");
    check(mkdtemp(name.data()) != nullptr);
    _path = name.data();
  }
  ~Scratch()
  {
    std::error_code ignored;
    std::filesystem::remove_all(_path, ignored);
  }
  Scratch(const Scratch&) = delete;
  Scratch& operator=(const Scratch&) = delete;
  Scratch(Scratch&&) = delete;
  Scratch& operator=(Scratch&&) = delete;

  [[nodiscard]] const std::filesystem::path& path() const
  {
    return _path;
  }
  [[nodiscard]] std::filesystem::path database() const
  {
    return _path / "clock.db";
  }
};

[[nodiscard]] inline clock_app::Stamp after(clock_app::Milliseconds elapsed)
{
  using namespace std::chrono_literals;
  return {.boot = 1h + elapsed,
          .wall = 10'000h + elapsed,
          .boot_id = "bbbbbbbb-bbbb-bbbb-bbbb-bbbbbbbbbbbb"};
}

[[nodiscard]] inline clock_app::Stamp after_reboot(clock_app::Milliseconds elapsed)
{
  using namespace std::chrono_literals;
  return {.boot = 10s,
          .wall = 10'000h + elapsed,
          .boot_id = "aaaaaaaa-aaaa-aaaa-aaaa-aaaaaaaaaaaa"};
}

struct Step
{
  clock_app::Milliseconds at;
  clock_app::Command command;
};

inline void apply(clock_app::Session& session, const Step& step)
{
  check(session.apply(after(step.at), step.command).has_value());
}

inline void execute(const std::filesystem::path& file, const char* statement)
{
  sqlite3* db{};
  check(sqlite3_open(file.c_str(), &db) == SQLITE_OK);
  check(sqlite3_exec(db, statement, nullptr, nullptr, nullptr) == SQLITE_OK);
  check(sqlite3_close(db) == SQLITE_OK);
}

#endif
