#include "command.h"

#include <errno.h>
#include <fcntl.h>
#include <spawn.h>
#include <stdio.h>
#include <string.h>
#include <sys/wait.h>
#include <unistd.h>

extern char** environ;

#define ARGUMENTS 96

// posix_spawn takes char *const[], so the caller's const strings are copied
// into storage this module owns instead of casting the qualifier away
struct arguments
{
  char* argv[ARGUMENTS];
  char storage[16384];
};

struct invocation
{
  const char* const* argv;
  int output;
};

static struct status copy_(const char* const* argv, struct arguments* arguments)
{
  size_t used = 0;
  size_t count = 0;
  for (; argv[count] != NULL; ++count) {
    const size_t size = strlen(argv[count]) + 1;
    if (count + 1 >= ARGUMENTS || size > sizeof arguments->storage - used) {
      return status_errno(argv[0], E2BIG);
    }
    arguments->argv[count] =
        memcpy(arguments->storage + used, argv[count], size);
    used += size;
  }
  arguments->argv[count] = NULL;
  return status_ok();
}

static struct status spawn_(struct invocation invocation, pid_t* child)
{
  if (invocation.argv[0] == NULL) {
    return status_errno("command", EINVAL);
  }
  struct arguments arguments;
  const struct status copied = copy_(invocation.argv, &arguments);
  if (copied.code != STATUS_OK) {
    return copied;
  }
  posix_spawn_file_actions_t actions;
  int error = posix_spawn_file_actions_init(&actions);
  if (error != 0) {
    return status_errno("spawn actions", error);
  }
  if (invocation.output >= 0) {
    error = posix_spawn_file_actions_adddup2(&actions, invocation.output,
                                             STDOUT_FILENO);
  }
  if (error == 0) {
    error = posix_spawnp(child, invocation.argv[0], &actions, NULL,
                         arguments.argv, environ);
  }
  posix_spawn_file_actions_destroy(&actions);
  if (error != 0) {
    return status_errno(invocation.argv[0], error);
  }
  return status_ok();
}

static struct status wait_(pid_t child, const char* name)
{
  int raw = 0;
  pid_t waited;
  do {
    waited = waitpid(child, &raw, 0);
  } while (waited < 0 && errno == EINTR);
  if (waited < 0) {
    return status_errno(name, errno);
  }
  if (WIFSIGNALED(raw)) {
    struct status status = status_fail((struct cause){STATUS_KILLED, name});
    status.errnum = WTERMSIG(raw);
    return status;
  }
  if (!WIFEXITED(raw) || WEXITSTATUS(raw) != 0) {
    struct status status = status_fail((struct cause){STATUS_EXITED, name});
    status.errnum = WIFEXITED(raw) ? WEXITSTATUS(raw) : -1;
    return status;
  }
  return status_ok();
}

static struct status drain_(int fd, struct output* output)
{
  output->length = 0;
  for (;;) {
    const size_t room = sizeof output->text - output->length - 1;
    if (room == 0) {
      return status_errno("command output", EFBIG);
    }
    const ssize_t count = read(fd, output->text + output->length, room);
    if (count < 0 && errno == EINTR) {
      continue;
    }
    if (count < 0) {
      return status_errno("command output", errno);
    }
    if (count == 0) {
      output->text[output->length] = '\0';
      return status_ok();
    }
    output->length += (size_t)count;
  }
}

struct status command_run(const char* const* argv)
{
  pid_t child = -1;
  const struct status spawned = spawn_((struct invocation){argv, -1}, &child);
  if (spawned.code != STATUS_OK) {
    return spawned;
  }
  return wait_(child, argv[0]);
}

struct status command_capture(const char* const* argv, struct output* output)
{
  int ends[2];
  if (pipe2(ends, O_CLOEXEC) < 0) {
    return status_errno("pipe", errno);
  }
  pid_t child = -1;
  const struct status spawned =
      spawn_((struct invocation){argv, ends[1]}, &child);
  close(ends[1]);
  if (spawned.code != STATUS_OK) {
    close(ends[0]);
    return spawned;
  }
  const struct status drained = drain_(ends[0], output);
  close(ends[0]);
  // reap the child even when reading failed, then report the read first
  const struct status waited = wait_(child, argv[0]);
  return drained.code != STATUS_OK ? drained : waited;
}
