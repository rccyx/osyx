#include "process.h"

#include "error.h"
#include "filesystem/filesystem.h"

#include <errno.h>
#include <fcntl.h>
#include <poll.h>
#include <signal.h>
#include <spawn.h>
#include <stdint.h>
#include <stdlib.h>
#include <string.h>
#include <sys/pidfd.h>
#include <sys/stat.h>
#include <sys/wait.h>
#include <time.h>
#include <unistd.h>

static volatile sig_atomic_t cancelled;

void cancel_processes(void)
{
  cancelled = 1;
}

struct command
{
  const char* const* args;
  const posix_spawn_file_actions_t* actions;
};

static int spawn_(pid_t* child, struct command command)
{
  if (!command.args[0])
    return EINVAL;
  size_t count = 0;
  while (command.args[count])
    count++;
  char** argv = calloc(count + 1, sizeof(*argv));
  if (!argv)
    return ENOMEM;
  for (size_t i = 0; i < count; i++)
    argv[i] = (char*)command.args[i];

  posix_spawnattr_t attributes;
  int error = posix_spawnattr_init(&attributes);
  if (!error) {
    error = posix_spawnattr_setflags(&attributes, POSIX_SPAWN_SETPGROUP);
    if (!error)
      error = posix_spawnattr_setpgroup(&attributes, 0);
    if (!error)
      error = posix_spawn(child, command.args[0], command.actions, &attributes,
                          argv, environ);
    posix_spawnattr_destroy(&attributes);
  }
  free(argv);
  return error;
}

// ppoll lets shutdown interrupt the wait without racing the cancellation flag
static int wait_for_child_(pid_t pid)
{
  int fd = pidfd_open(pid, 0);
  if (fd < 0)
    return errno;
  sigset_t mask, previous;
  sigemptyset(&mask);
  sigaddset(&mask, SIGTERM);
  sigaddset(&mask, SIGINT);
  if (sigprocmask(SIG_BLOCK, &mask, &previous) < 0) {
    int error = errno;
    close(fd);
    return error;
  }
  struct pollfd event = {.fd = fd, .events = POLLIN};
  const struct timespec timeout = {.tv_sec = 120};
  int error = ECANCELED;
  if (!cancelled) {
    int ready = ppoll(&event, 1, &timeout, &previous);
    error = ready < 0 ? errno : ready == 0 ? ETIMEDOUT : 0;
  }
  sigprocmask(SIG_SETMASK, &previous, NULL);
  close(fd);
  return error;
}

static int spawn_and_wait_(struct command command, struct child* child)
{
  pid_t pid;
  int error = spawn_(&pid, command);
  if (error)
    return error;
  error = wait_for_child_(pid);
  if (error)
    kill(-pid, SIGKILL);
  int status;
  pid_t waited;
  do {
    waited = waitpid(pid, &status, 0);
  } while (waited < 0 && errno == EINTR);
  if (error)
    return error;
  if (waited < 0 || lseek(child->output, 0, SEEK_SET) < 0)
    return errno;
  child->status =
      WIFEXITED(status) ? WEXITSTATUS(status) : 128 + WTERMSIG(status);
  return 0;
}

struct streams
{
  int input;
  struct child* child;
};

static int redirect_and_run_(const char* const args[], struct streams streams)
{
  posix_spawn_file_actions_t actions;
  int error = posix_spawn_file_actions_init(&actions);
  if (error)
    return error;
  error =
      posix_spawn_file_actions_adddup2(&actions, streams.input, STDIN_FILENO);
  if (!error)
    error = posix_spawn_file_actions_adddup2(&actions, streams.child->output,
                                             STDOUT_FILENO);
  if (!error)
    error = posix_spawn_file_actions_adddup2(&actions, streams.child->error,
                                             STDERR_FILENO);
  if (!error)
    error = spawn_and_wait_((struct command){args, &actions}, streams.child);
  posix_spawn_file_actions_destroy(&actions);
  return error;
}

static int capture_output_(const char* const args[], struct streams streams)
{
  if (streams.input < 0)
    return errno;
  streams.child->output = memory_file();
  if (streams.child->output < 0)
    return errno;
  streams.child->error = memory_file();
  if (streams.child->error < 0)
    return errno;
  return redirect_and_run_(args, streams);
}

static int prepare_input_(int input)
{
  if (input < 0)
    return open("/dev/null", O_RDONLY | O_CLOEXEC);
  return lseek(input, 0, SEEK_SET) < 0 ? -1 : input;
}

// independent anonymous streams keep a full stderr pipe from blocking stdout
struct child run(const char* const args[], int input)
{
  struct child child = {.output = -1, .error = -1};
  if (cancelled) {
    child.launch_error = ECANCELED;
    return child;
  }
  if (!args || !args[0]) {
    child.launch_error = EINVAL;
    return child;
  }
  int source = prepare_input_(input);
  child.launch_error = capture_output_(args, (struct streams){source, &child});
  if (input < 0 && source >= 0)
    close(source);
  if (child.launch_error) {
    close_child(&child);
    errno = child.launch_error;
    io_failure(args[0]);
  }
  return child;
}

static char* read_all_(int fd, size_t size)
{
  char* text = malloc(size + 1);
  if (!text)
    return NULL;
  size_t offset = 0;
  while (offset < size) {
    ssize_t count = pread(fd, text + offset, size - offset, (off_t)offset);
    if (count < 0 && errno == EINTR)
      continue;
    if (count <= 0) {
      const int error = count < 0 ? errno : EIO;
      free(text);
      errno = error;
      return NULL;
    }
    offset += (size_t)count;
  }
  text[size] = '\0';
  return text;
}

char* read_stream(int fd, size_t* length)
{
  struct stat st;
  if (fstat(fd, &st) < 0)
    return NULL;
  if (st.st_size < 0 || (uintmax_t)st.st_size >= SIZE_MAX) {
    errno = EOVERFLOW;
    return NULL;
  }
  size_t size = (size_t)st.st_size;
  char* text = read_all_(fd, size);
  if (text && length)
    *length = size;
  return text;
}

void close_child(struct child* child)
{
  if (child->output >= 0)
    close(child->output);
  child->output = -1;
  if (child->error >= 0)
    close(child->error);
  child->error = -1;
}
