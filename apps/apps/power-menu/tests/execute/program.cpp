#include "action/execute.hpp"
#include "harness/check.hpp"

#include <QStringList>
#include <sys/wait.h>
#include <unistd.h>

namespace {
int _exit_code(const QStringList& command)
{
  const auto child = fork();
  check(child >= 0);
  if (child == 0) {
    static_cast<void>(power::execute(command));
    _exit(99);
  }
  int status = 0;
  check(waitpid(child, &status, 0) == child);
  check(WIFEXITED(status));
  return WEXITSTATUS(status);
}

void command_replaces_the_menu()
{
  check(_exit_code({"/usr/bin/test", "two words", "=", "two words"}) == 0);
  check(_exit_code({"false"}) == 1);
}

void missing_command_is_an_error()
{
  check(!power::execute({"/not-a-real-program"}));
}
}

int main()
{
  command_replaces_the_menu();
  missing_command_is_an_error();
}
