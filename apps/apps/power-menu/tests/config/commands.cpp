#include "action/action.hpp"
#include "config/config.hpp"
#include "harness/check.hpp"
#include "harness/file.hpp"

#include <QByteArray>
#include <QStringList>
#include <QTemporaryDir>
#include <ryx/ryx.hpp>

namespace {
bool _accepts(const QByteArray& contents)
{
  const QTemporaryDir directory;
  const auto path = directory.filePath("config.toml");
  write_file(path, contents);
  return ryx::Result(power::config::load_commands(path)).has_value();
}

void quoted_path_stays_one_argument()
{
  const QTemporaryDir directory;
  const auto path = directory.filePath("config.toml");
  write_file(path,
             "[actions]\nshutdown='systemctl poweroff'\n"
             "lock='hyprlock --config \"/tmp/my config.conf\"'\n"
             "reboot='systemctl reboot'\nsuspend='systemctl suspend'\n"
             "hibernate='systemctl hibernate'\n");
  const ryx::Result commands = power::config::load_commands(path);
  check(commands.has_value());
  check(commands->at(power::index(power::Action::lock)) ==
        QStringList{"hyprlock", "--config", "/tmp/my config.conf"});
  check(commands->at(power::index(power::Action::hibernate)) ==
        QStringList{"systemctl", "hibernate"});
}

void incomplete_or_unknown_actions_are_refused()
{
  const QByteArray four =
      "[actions]\nlock='a'\nsuspend='a'\nreboot='a'\n"
      "shutdown='a'\n";
  check(_accepts(four + "hibernate='a'\n"));
  check(!_accepts(four));
  check(!_accepts(four + "hibernate='  '\n"));
  check(!_accepts(four + "hibernate=1\n"));
  check(!_accepts(four + "sleep='a'\n"));
  check(!_accepts(four + "hibernate='a'\n[theme]\nconfirm='#E7BE5B'\n"));
  check(!_accepts("[actions"));
}

void missing_file_is_an_error()
{
  const QTemporaryDir directory;
  check(!ryx::Result(
      power::config::load_commands(directory.filePath("config.toml"))));
}
}

int main()
{
  quoted_path_stays_one_argument();
  incomplete_or_unknown_actions_are_refused();
  missing_file_is_an_error();
}
