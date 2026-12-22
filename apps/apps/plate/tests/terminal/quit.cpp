#include "harness/check.hpp"
#include "terminal/terminal.hpp"

#include <array>
#include <chrono>
#include <cstddef>
#include <cstdlib>
#include <filesystem>
#include <format>
#include <fstream>
#include <poll.h>
#include <pty.h>
#include <span>
#include <string>
#include <string_view>
#include <sys/ioctl.h>
#include <sys/types.h>
#include <sys/wait.h>
#include <termios.h>
#include <thread>
#include <unistd.h>

namespace {
using namespace std::chrono_literals;

constexpr std::string_view QUESTION = "\x1b[c";
constexpr std::string_view LATE_ANSWERS = "\x1b_Gi=7,p=1;OK\x1b\\\x1b[?62;c";

std::filesystem::path _shared_file(pid_t owner)
{
  constexpr std::string_view folder = "/dev/shm/osyx-plate-";
  std::ifstream maps(std::format("/proc/{}/maps", owner));
  std::string line;
  while (std::getline(maps, line)) {
    if (const auto at = line.find(folder); at != std::string::npos) {
      return line.substr(at);
    }
  }
  return {};
}

void _show_one_picture()
{
  plate::Terminal terminal;
  check(terminal.open().has_value());
  const plate::Picture picture{
      .layer = plate::Layer::badge,
      .box = {.x = 0, .y = 0, .width = 4, .height = 4}
  };
  check(terminal.show(picture, [](std::span<std::byte>) {}).has_value());
  check(terminal.flush().has_value());
}

[[noreturn]] void _quit_and_look_for_leftovers()
{
  _show_one_picture();
  termios raw{};
  check(::tcgetattr(STDIN_FILENO, &raw) == 0);
  ::cfmakeraw(&raw);
  check(::tcsetattr(STDIN_FILENO, TCSANOW, &raw) == 0);
  pollfd keyboard{.fd = STDIN_FILENO, .events = POLLIN, .revents = 0};
  std::_Exit(::poll(&keyboard, 1, 600) == 0 ? EXIT_SUCCESS : EXIT_FAILURE);
}

std::string _read_until(int terminal, std::string_view wanted)
{
  std::string seen;
  std::array<char, 4096> bytes{};
  pollfd ready{.fd = terminal, .events = POLLIN, .revents = 0};
  while (!seen.contains(wanted) && ::poll(&ready, 1, 1000) > 0) {
    const auto size = ::read(terminal, bytes.data(), bytes.size());
    if (size <= 0) {
      break;
    }
    seen.append(bytes.data(), static_cast<std::size_t>(size));
  }
  return seen;
}

void a_slow_terminal_never_answers_into_the_shell()
{
  winsize window{.ws_row = 24, .ws_col = 80, .ws_xpixel = 640, .ws_ypixel = 384};
  int terminal = -1;
  const auto child = ::forkpty(&terminal, nullptr, nullptr, &window);
  check(child >= 0);
  if (child == 0) {
    _quit_and_look_for_leftovers();
  }
  const auto seen = _read_until(terminal, QUESTION);
  std::this_thread::sleep_for(250ms);
  check(seen.contains("a=T"));
  const auto picture = _shared_file(child);
  check(std::filesystem::exists(picture));
  check(::write(terminal, LATE_ANSWERS.data(), LATE_ANSWERS.size()) > 0);
  static_cast<void>(_read_until(terminal, "never"));
  int status = 0;
  check(::waitpid(child, &status, 0) == child);
  check(WIFEXITED(status) && WEXITSTATUS(status) == EXIT_SUCCESS);
  ::close(terminal);
  check(!std::filesystem::exists(picture));
}
}

int main()
{
  a_slow_terminal_never_answers_into_the_shell();
}
