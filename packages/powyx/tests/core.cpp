#include "config/config.hpp"
#include "model/selection.hpp"
#include "platform/exec.hpp"
#include "platform/instance.hpp"

#include <QCoreApplication>
#include <QTemporaryDir>
#include <algorithm>
#include <array>
#include <chrono>
#include <cstdlib>
#include <filesystem>
#include <fstream>
#include <iostream>
#include <string_view>
#include <sys/wait.h>
#include <unistd.h>

namespace {

using model::Action;
using namespace std::chrono_literals;

constexpr std::string_view ACTIONS = R"([actions]
shutdown = "systemctl poweroff"
lock = "hyprlock --config \"/tmp/my config.conf\""
reboot = "systemctl reboot"
suspend = "systemctl suspend"
)";

constexpr std::string_view THEME = R"([theme]
confirm = "#E7BE5B" # inline comment
)";

void _require(bool condition, std::string_view message)
{
  if (!condition) {
    std::cerr << message << '\n';
    std::exit(EXIT_FAILURE);
  }
}

void _write(const std::filesystem::path& path, std::string_view contents)
{
  std::ofstream file(path);
  file << contents;
  file.close();
  _require(static_cast<bool>(file), "cannot create isolated test fixture");
}

void _immediate_actions()
{
  for (const auto action : {Action::lock, Action::suspend}) {
    model::Selection state;
    _require(state.activate(action, 0ms) == action, "first click must select immediate action");
    _require(!state.pending(), "immediate action must not arm confirmation");
  }
}

void _destructive_confirmation()
{
  for (const auto action : {Action::reboot, Action::shutdown}) {
    model::Selection state;
    _require(!state.activate(action, 0ms), "first click must not select destructive action");
    _require(state.pending() == action, "first click must arm that action");
    _require(state.activate(action, 3499ms) == action, "second click must confirm action");
    _require(!state.pending(), "confirmation must clear after selection");
  }
}

void _confirmation_timeout()
{
  model::Selection state;
  _require(!state.activate(Action::reboot, 0ms), "first click must arm");
  state.expire(3500ms);
  _require(!state.pending(), "confirmation must expire at 3500 ms");
  _require(!state.activate(Action::reboot, 3500ms), "expired click must arm again");
  _require(!state.activate(Action::reboot, 7001ms), "late clicks must never confirm");
}

void _confirmation_switch()
{
  model::Selection state;
  _require(!state.activate(Action::reboot, 0ms), "reboot must arm");
  _require(!state.activate(Action::shutdown, 10ms), "shutdown must arm separately");
  _require(state.pending() == Action::shutdown, "only one action may remain armed");
  _require(!state.activate(Action::reboot, 20ms), "reboot must rearm after switching");
  _require(state.activate(Action::lock, 30ms) == Action::lock, "lock remains immediate");
  _require(!state.pending(), "immediate selection must clear armed action");
}

void _config_commands_and_color()
{
  const QTemporaryDir directory;
  _require(directory.isValid(), "cannot create config fixture");
  const auto path = std::filesystem::path(directory.path().toStdString());
  _write(path / "config.toml", ACTIONS);
  _write(path / "theme.toml", THEME);
  const auto cfg = config::load(path);
  _require(cfg.has_value(), "valid TOML must load");
  const auto& command = cfg->commands.at(model::index(Action::lock));
  _require(command == std::vector<std::string>{"hyprlock", "--config", "/tmp/my config.conf"},
           "quoted path must stay one argument");
  _require(cfg->confirm == "#E7BE5B", "confirmation color must retain its value");
  _write(path / "theme.toml", "[theme]\nconfirm = \"#B8BAB4\"\n");
  const auto theme = config::load_theme(path);
  _require(theme == "#B8BAB4", "theme reload must read the rewritten color");
}

void _config_invalid_values()
{
  const QTemporaryDir directory;
  _require(directory.isValid(), "cannot create config fixture");
  const auto path = std::filesystem::path(directory.path().toStdString());
  _write(path / "config.toml", ACTIONS);
  const std::array themes{
      std::string_view("[theme]\nconfirm = \"#XYZ123\""),
      std::string_view("[theme]\nconfirm = 42"),
      std::string_view("[theme]\nconfirm = \"#E7BE5B\"\nextra = true"),
      std::string_view("confirm = \"#E7BE5B\""),
      std::string_view(R"([theme]
confirm = "#E7BE5B"
[actions]
lock = "hyprlock")"),
  };
  for (const auto theme : themes) {
    _write(path / "theme.toml", theme);
    const auto cfg = config::load(path);
    _require(!cfg && cfg.error().code == yx::ErrorCode::config_value, "invalid theme must fail");
  }
  _write(path / "theme.toml", THEME);
  auto contents = std::string(ACTIONS);
  const auto start = contents.find("shutdown =");
  contents.replace(start, contents.find('\n', start) - start, "shutdown = \"  \"");
  _write(path / "config.toml", contents);
  const auto cfg = config::load(path);
  _require(!cfg && cfg.error().code == yx::ErrorCode::config_value, "empty action must fail");
  _write(path / "config.toml", std::string(ACTIONS) + std::string(THEME));
  const auto mixed = config::load(path);
  _require(!mixed && mixed.error().code == yx::ErrorCode::config_value,
           "theme in config.toml must fail");
}

void _config_read_failure()
{
  const QTemporaryDir directory;
  _require(directory.isValid(), "cannot create config fixture");
  const auto path = std::filesystem::path(directory.path().toStdString());
  const auto missing = config::load(path);
  _require(!missing && missing.error().code == yx::ErrorCode::config_read,
           "missing config must fail");
  _write(path / "config.toml", ACTIONS);
  const auto no_theme = config::load(path);
  _require(!no_theme && no_theme.error().code == yx::ErrorCode::config_read,
           "missing theme must fail");
  _write(path / "theme.toml", "[theme]\nconfirm = \"unterminated");
  const auto malformed = config::load(path);
  _require(!malformed && malformed.error().code == yx::ErrorCode::config_read,
           "malformed TOML must fail");
}

void _instance_exclusion()
{
  const QTemporaryDir directory;
  _require(directory.isValid(), "cannot create lock fixture");
  const auto path = std::filesystem::path(directory.path().toStdString()) / "powyx.lock";
  {
    const auto first = platform::Instance::acquire(path);
    _require(first && first->has_value(), "first instance must own lock");
    const auto duplicate = platform::Instance::acquire(path);
    _require(duplicate && !duplicate->has_value(), "concurrent instance must be excluded");
  }
  const auto next = platform::Instance::acquire(path);
  _require(next && next->has_value(), "lock must be reusable after owner exits");
}

void _instance_symlink()
{
  const QTemporaryDir directory;
  _require(directory.isValid(), "cannot create lock fixture");
  const auto root = std::filesystem::path(directory.path().toStdString());
  const auto target = root / "target";
  const auto link = root / "lock";
  _write(target, "original");
  std::error_code error;
  std::filesystem::create_symlink(target, link, error);
  _require(!error, "cannot create symlink fixture");
  const auto instance = platform::Instance::acquire(link);
  _require(!instance && instance.error().code == yx::ErrorCode::instance_lock,
           "instance lock must reject symlinks");
  std::ifstream file(target);
  std::string contents;
  file >> contents;
  _require(contents == "original", "symlink target must remain unchanged");
}

void _action_exit_status()
{
  // exec must replace only the test child, never run any real power action.
  const auto child = fork();
  _require(child >= 0, "cannot fork test child");
  if (child == 0) {
    const auto status = platform::exec({"/usr/bin/test", "two words", "=", "two words"});
    _exit(status ? 99 : 98);
  }
  int status = 0;
  _require(waitpid(child, &status, 0) == child, "cannot reap test child");
  _require(WIFEXITED(status) && WEXITSTATUS(status) == 0, "exec must preserve quoted arguments");

  const auto failing = fork();
  _require(failing >= 0, "cannot fork failing child");
  if (failing == 0) {
    const auto executed = platform::exec({"/usr/bin/false"});
    _exit(executed ? 99 : 98);
  }
  _require(waitpid(failing, &status, 0) == failing, "cannot reap failing child");
  _require(WIFEXITED(status) && WEXITSTATUS(status) == 1, "exec must preserve action exit status");
}

void _action_missing_executable()
{
  const auto launched = platform::exec({"/powyx-nonexistent-command"});
  _require(!launched && launched.error().code == yx::ErrorCode::action_exec,
           "missing executable must report an action error");
}

struct Test
{
  std::string_view name;
  void (*run)();
};

constexpr std::array TESTS{
    Test{.name = "immediate_actions",         .run = _immediate_actions        },
    Test{.name = "destructive_confirmation",  .run = _destructive_confirmation },
    Test{.name = "confirmation_timeout",      .run = _confirmation_timeout     },
    Test{.name = "confirmation_switch",       .run = _confirmation_switch      },
    Test{.name = "config_commands_and_color", .run = _config_commands_and_color},
    Test{.name = "config_invalid_values",     .run = _config_invalid_values    },
    Test{.name = "config_read_failure",       .run = _config_read_failure      },
    Test{.name = "instance_exclusion",        .run = _instance_exclusion       },
    Test{.name = "instance_symlink",          .run = _instance_symlink         },
    Test{.name = "action_exit_status",        .run = _action_exit_status       },
    Test{.name = "action_missing_executable", .run = _action_missing_executable},
};

} // namespace

int main(int argc, char** argv)
{
  QCoreApplication application(argc, argv);
  _require(argc == 2, "expected test name");
  const std::string_view name(argv[1]);
  const auto* const test = std::find_if(
      TESTS.begin(), TESTS.end(), [name](const Test& candidate) { return candidate.name == name; });
  if (test == TESTS.end()) {
    return EXIT_FAILURE;
  }
  test->run();
  return EXIT_SUCCESS;
}
