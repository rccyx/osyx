#include "daemon.h"
#include "filesystem/filesystem.h"
#include "notify.h"

#include <errno.h>
#include <fcntl.h>
#include <stdlib.h>
#include <string.h>
#include <sys/file.h>
#include <sys/stat.h>
#include <unistd.h>

static char* resolve_directory_(const char* variable, const char* fallback)
{
  const char* value = getenv(variable);
  if (value && value[0] == '/')
    return strdup(value);
  const char* home = getenv("HOME");
  return home && home[0] == '/' ? join(home, fallback) : NULL;
}

static bool configure_environment_(void)
{
  const char* const remove[] = {"GIT_DIR",
                                "GIT_WORK_TREE",
                                "GIT_COMMON_DIR",
                                "GIT_INDEX_FILE",
                                "GIT_OBJECT_DIRECTORY",
                                "GIT_ALTERNATE_OBJECT_DIRECTORIES",
                                "GIT_NAMESPACE",
                                "GIT_CONFIG",
                                "GIT_CONFIG_COUNT",
                                "GIT_CONFIG_PARAMETERS",
                                "GIT_AUTHOR_NAME",
                                "GIT_AUTHOR_EMAIL",
                                "GIT_AUTHOR_DATE",
                                "GIT_COMMITTER_NAME",
                                "GIT_COMMITTER_EMAIL",
                                "GIT_COMMITTER_DATE",
                                "GIT_SSH",
                                "GIT_SSH_COMMAND",
                                "GIT_ASKPASS",
                                "SSH_ASKPASS",
                                "GIT_TRACE",
                                "GIT_TRACE_PACKET",
                                "GIT_TRACE2",
                                "GIT_TRACE2_EVENT",
                                "GIT_TRACE2_PERF"};
  for (size_t i = 0; i < sizeof(remove) / sizeof(remove[0]); ++i)
    if (unsetenv(remove[i]) < 0)
      return false;
  const struct
  {
    const char* name;
    const char* value;
  } settings[] = {{"GIT_NO_REPLACE_OBJECTS", "1"},
                  {"GIT_TERMINAL_PROMPT", "0"},
                  {"LC_ALL", "C"}};
  for (size_t i = 0; i < sizeof(settings) / sizeof(settings[0]); i++)
    if (setenv(settings[i].name, settings[i].value, 1) < 0)
      return false;
  return true;
}

static enum failure open_store_(const char* path)
{
  int root = open(path, O_RDONLY | O_DIRECTORY | O_NOFOLLOW | O_CLOEXEC);
  if (root < 0)
    return io_failure("open store");
  if (fchdir(root) < 0) {
    enum failure failure = io_failure("enter store");
    close(root);
    return failure;
  }
  return daemon_loop(root, path);
}

static enum failure lock_store_(const char* storage, const char* path)
{
  if (!make_dirs(storage))
    return io_failure("create state directory");
  char* lock_path = join(storage, "lock");
  if (!lock_path)
    return io_failure("resolve lock");
  int lock = open(lock_path, O_CREAT | O_RDWR | O_NOFOLLOW | O_CLOEXEC, 0600);
  free(lock_path);
  if (lock < 0)
    return io_failure("open lock");
  enum failure failure = SUCCESS;
  if (flock(lock, LOCK_EX | LOCK_NB) == 0)
    failure = open_store_(path);
  else if (errno != EWOULDBLOCK)
    failure = io_failure("lock store");
  close(lock);
  return failure;
}

static enum failure start_daemon_(void)
{
  if (!configure_environment_())
    return io_failure("configure environment");
  char* home = resolve_directory_("XDG_DATA_HOME", ".local/share");
  char* state = resolve_directory_("XDG_STATE_HOME", ".local/state");
  char* path = home ? join(home, "yx-secrets") : NULL;
  char* storage = state ? join(state, "secrets-sync") : NULL;
  free(home);
  free(state);
  enum failure failure = path && storage ? lock_store_(storage, path) : STOPPED;
  free(path);
  free(storage);
  return failure;
}

int main(void)
{
  umask(0077);
  enum failure failure = start_daemon_();
  if (!failure)
    return EXIT_SUCCESS;
  notify(STOPPED);
  return EXIT_FAILURE;
}
