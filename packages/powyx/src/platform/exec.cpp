#include "platform/exec.hpp"

#include <QStandardPaths>
#include <QString>
#include <algorithm>
#include <cerrno>
#include <iterator>
#include <system_error>
#include <unistd.h>

namespace platform {

yx::Result<void> exec(std::vector<std::string> command)
{
  const auto executable =
      QStandardPaths::findExecutable(QString::fromStdString(command.front())).toStdString();
  if (executable.empty()) {
    return std::unexpected(yx::Error{
        .code = yx::ErrorCode::action_exec,
        .message = "action executable was not found",
        .detail = command.front(),
    });
  }

  std::vector<char*> argv;
  argv.reserve(command.size() + 1);
  std::transform(command.begin(), command.end(), std::back_inserter(argv),
                 // cppcheck-suppress constParameterReference
                 [](std::string& word) { return word.data(); });
  argv.push_back(nullptr);

  // replace the closed menu directly so the selected command owns the exit status.
  execv(executable.c_str(), argv.data());

  return std::unexpected(yx::Error{
      .code = yx::ErrorCode::action_exec,
      .message = "cannot execute power action",
      .detail = executable + ": " + std::generic_category().message(errno),
  });
}

} // namespace platform
