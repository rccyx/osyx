#include "harness/check.hpp"
#include "terminal/terminal.hpp"

#include <algorithm>
#include <array>
#include <cerrno>
#include <chrono>
#include <csignal>
#include <cstdlib>
#include <functional>
#include <poll.h>
#include <pty.h>
#include <string>
#include <string_view>
#include <sys/ioctl.h>
#include <sys/types.h>
#include <sys/wait.h>
#include <termios.h>
#include <unistd.h>

namespace {
using namespace std::chrono_literals;
using clock_app::EventKind;
using clock_app::Terminal;
using Steady = std::chrono::steady_clock;

[[nodiscard]] bool _same_attributes(const termios& before, const termios& after)
{
  if (before.c_iflag != after.c_iflag || before.c_oflag != after.c_oflag ||
      before.c_cflag != after.c_cflag || before.c_lflag != after.c_lflag ||
      before.c_line != after.c_line ||
      ::cfgetispeed(&before) != ::cfgetispeed(&after) ||
      ::cfgetospeed(&before) != ::cfgetospeed(&after))
  {
    return false;
  }
  return std::equal(std::begin(before.c_cc), std::end(before.c_cc),
                    std::begin(after.c_cc));
}

struct Observed
{
  std::reference_wrapper<Terminal> terminal;
  bool resize{};
  bool digit{};
  bool click{};
  bool quit{};
};

void _observe(Observed& observed, const clock_app::Event& event)
{
  switch (event.kind) {
    case EventKind::resize:
    {
      const auto dims = observed.terminal.get().size();
      observed.resize = dims && dims->width == 640 && dims->height == 400;
      break;
    }
    case EventKind::digit:
      observed.digit = event.value == 7;
      break;
    case EventKind::click:
      observed.click = event.x == 19 && event.y == 29;
      break;
    case EventKind::quit:
      observed.quit = true;
      break;
    default:
      break;
  }
}

void _receive_events(Terminal& terminal)
{
  Observed observed{.terminal = terminal};
  const auto deadline = Steady::now() + 3s;
  while (!observed.quit && Steady::now() < deadline) {
    const auto events = terminal.wait(100ms);
    check(events.has_value());
    for (const auto& event : *events) {
      _observe(observed, event);
    }
  }
  check(observed.resize && observed.digit && observed.click && observed.quit);
}

void _use(Terminal& terminal)
{
  const auto size = terminal.size();
  check(size.has_value());
  check(*size ==
        clock_app::Size{.width = 800, .height = 480, .cols = 80, .rows = 24});
  termios raw{};
  constexpr tcflag_t COOKED = ICANON | ECHO | ISIG;
  check(::tcgetattr(STDIN_FILENO, &raw) == 0 && (raw.c_lflag & COOKED) == 0U);
  const clock_app::Texture texture{
      .id = 1,
      .width = 10,
      .height = 10,
      .png = {137, 80, 78, 71, 13, 10, 26, 10}
  };
  const std::array placements{
      clock_app::Placement{.texture = texture, .x = 0, .y = 0}
  };
  check(terminal.present(*size, placements).has_value());
  _receive_events(terminal);
}

void _run_clock_side()
{
  static_cast<void>(::unsetenv("TMUX"));
  termios before{};
  check(::tcgetattr(STDIN_FILENO, &before) == 0);
  {
    Terminal terminal;
    check(terminal.open().has_value());
    _use(terminal);
  }
  termios after{};
  check(::tcgetattr(STDIN_FILENO, &after) == 0);
  check(_same_attributes(before, after));
}

struct Transcript
{
  int master;
  std::reference_wrapper<std::string> text;
};

[[nodiscard]] bool _append_pending(Transcript transcript,
                                   std::array<char, 4096>& buffer)
{
  pollfd descriptor{.fd = transcript.master, .events = POLLIN, .revents = 0};
  const int ready = ::poll(&descriptor, 1U, 50);
  if (ready == 0 || (ready < 0 && errno == EINTR)) {
    return true;
  }
  if (ready < 0 || (static_cast<unsigned int>(descriptor.revents) &
                    static_cast<unsigned int>(POLLIN)) == 0U)
  {
    return false;
  }
  const auto count = ::read(transcript.master, buffer.data(), buffer.size());
  if (count <= 0) {
    return false;
  }
  transcript.text.get().append(buffer.data(), static_cast<std::size_t>(count));
  return true;
}

[[nodiscard]] bool _read_until(Transcript transcript, std::string_view marker)
{
  const auto deadline = Steady::now() + 3s;
  std::array<char, 4096> buffer{};
  while (!transcript.text.get().contains(marker) && Steady::now() < deadline) {
    if (!_append_pending(transcript, buffer)) {
      return false;
    }
  }
  return transcript.text.get().contains(marker);
}

[[nodiscard]] bool _write(int master, std::string_view bytes)
{
  while (!bytes.empty()) {
    const auto count = ::write(master, bytes.data(), bytes.size());
    if (count < 0 && errno == EINTR) {
      continue;
    }
    if (count <= 0) {
      return false;
    }
    bytes.remove_prefix(static_cast<std::size_t>(count));
  }
  return true;
}

[[nodiscard]] bool _speak_kitty(Transcript peer)
{
  const auto& transcript = peer.text.get();
  const auto master = peer.master;
  if (!_read_until(peer, "\x1b[c")) {
    return false;
  }
  constexpr std::string_view prefix = "\x1b_Gi=";
  const auto start = transcript.find(prefix);
  if (start == std::string::npos) {
    return false;
  }
  const auto end = transcript.find(',', start + prefix.size());
  if (end == std::string::npos) {
    return false;
  }
  const auto id =
      transcript.substr(start + prefix.size(), end - start - prefix.size());
  if (!_write(master, "\x1b_Gi=" + id + ";OK\x1b\\\x1b[?62;4c") ||
      !_read_until(peer, "\x1b[?2026l"))
  {
    return false;
  }
  winsize smaller{.ws_row = 20, .ws_col = 64, .ws_xpixel = 640, .ws_ypixel = 400};
  if (::ioctl(master, TIOCSWINSZ, &smaller) < 0 ||
      !_write(master, "7\x1b[<0;20;30M"))
  {
    return false;
  }
  if (!_write(master, "\x1b[27u") || !_read_until(peer, "\x1b[?1049l")) {
    return false;
  }
  const auto deletion = "\x1b_Ga=d,d=I,q=2,i=" + id + ";\x1b\\";
  return transcript.find("\x1b[?1049h") != std::string::npos &&
         transcript.find("\x1b[?1016h") != std::string::npos &&
         transcript.find("a=t,f=100") != std::string::npos &&
         transcript.find("a=p,q=2") != std::string::npos &&
         transcript.find(deletion) != std::string::npos &&
         transcript.find("\x1b[?1016l") != std::string::npos &&
         transcript.find("\x1b[<1u") != std::string::npos;
}

void session_draws_reads_input_and_restores_the_terminal()
{
  int master = -1;
  winsize initial{.ws_row = 24, .ws_col = 80, .ws_xpixel = 800, .ws_ypixel = 480};
  const pid_t child = ::forkpty(&master, nullptr, nullptr, &initial);
  check(child >= 0);
  if (child == 0) {
    _run_clock_side();
    std::_Exit(EXIT_SUCCESS);
  }
  std::string transcript;
  const bool spoke = _speak_kitty({.master = master, .text = transcript});
  if (!spoke) {
    static_cast<void>(::kill(child, SIGKILL));
  }
  int status{};
  const auto reaped = ::waitpid(child, &status, 0);
  ::close(master);
  check(spoke);
  check(reaped == child && WIFEXITED(status) &&
        WEXITSTATUS(status) == EXIT_SUCCESS);
}
}

int main()
{
  session_draws_reads_input_and_restores_the_terminal();
}
