#include "window.h"

#include "callback.h"
#include "report.h"
#include "session.h"

#include <errno.h>
#include <signal.h>
#include <spawn.h>
#include <stdbool.h>
#include <stdio.h>
#include <stdlib.h>
#include <string.h>
#include <sys/epoll.h>
#include <sys/socket.h>
#include <sys/wait.h>
#include <unistd.h>

// a window that stopped reading, the history alone can be a few MB
static const size_t MAX_UNSENT = (size_t)64 << 20;
static const instant CRASH_PERIOD = 30000;

static int spawn_(struct window* w, int line)
{
  posix_spawn_file_actions_t files;
  int error = posix_spawn_file_actions_init(&files);
  if (error)
    return -error;
  posix_spawnattr_t attributes;
  error = posix_spawnattr_init(&attributes);
  if (error)
    goto files_done;
  // herald reads its signals from the event loop, the window needs them back
  sigset_t none;
  sigemptyset(&none);
  error = posix_spawnattr_setsigmask(&attributes, &none);
  if (!error)
    error = posix_spawnattr_setflags(&attributes, POSIX_SPAWN_SETSIGMASK);
  if (!error)
    error = posix_spawn_file_actions_adddup2(&files, line, STDIN_FILENO);
  if (!error) {
    char* const args[] = {w->setup.program, NULL};
    pid_t pid;
    error = posix_spawn(&pid, args[0], &files, &attributes, args, environ);
    if (!error)
      w->pid = pid;
  }
  posix_spawnattr_destroy(&attributes);
files_done:
  posix_spawn_file_actions_destroy(&files);
  return -error;
}

static void stop_(struct window* w)
{
  sd_event_source_disable_unref(w->source);
  if (w->line >= 0)
    close(w->line);
  if (w->pid) {
    kill(w->pid, SIGKILL);
    while (waitpid(w->pid, NULL, 0) < 0 && errno == EINTR)
      ;
  }
  free(w->unsent);
  *w = (struct window){.setup = w->setup, .crashes = w->crashes, .line = -1};
}

static int flush_(struct window* w)
{
  const ssize_t sent =
      send(w->line, w->unsent + w->sent, w->unsent_size - w->sent,
           MSG_NOSIGNAL | MSG_DONTWAIT);
  if (sent < 0)
    return errno == EAGAIN || errno == EINTR ? 0 : -errno;
  w->sent += (size_t)sent;
  if (w->sent < w->unsent_size)
    return 0;
  free(w->unsent);
  w->unsent = NULL;
  w->unsent_size = 0;
  w->sent = 0;
  return sd_event_source_set_io_events(w->source, EPOLLIN);
}

static int listen_(struct window* w)
{
  const ssize_t got = recv(w->line, w->answer + w->answer_size,
                           sizeof(w->answer) - w->answer_size, MSG_DONTWAIT);
  if (got < 0)
    return errno == EAGAIN || errno == EINTR ? 0 : -errno;
  if (!got)
    return -ECONNRESET;
  char* start = w->answer;
  size_t left = w->answer_size + (size_t)got;
  char* end;
  while ((end = memchr(start, '\n', left))) {
    *end = 0;
    w->setup.heard(w->setup.data, start);
    left -= (size_t)(end + 1 - start);
    start = end + 1;
  }
  for (size_t i = 0; i < left; i++)
    w->answer[i] = start[i];
  w->answer_size = left;
  // a line that never ends
  return left == sizeof(w->answer) ? -EMSGSIZE : 0;
}

// true for the third crash in a short time
static bool crashing_(struct crashes* crashes)
{
  const instant now = monotonic_ms();
  const instant third = crashes->earlier;
  *crashes = (struct crashes){.last = now, .earlier = crashes->last};
  return third && now - third < CRASH_PERIOD;
}

static int start_(struct window* w);

static int ready_(sd_event_source* source, int fd, uint32_t events, void* data)
{
  (void)source;
  (void)fd;
  struct window* w = data;
  int rc = events & EPOLLOUT ? flush_(w) : 0;
  if (rc >= 0 && events & (EPOLLIN | EPOLLHUP | EPOLLERR))
    rc = listen_(w);
  if (rc >= 0)
    return HANDLED;
  report("talk to the window", rc);
  stop_(w);
  w->setup.lost(w->setup.data);
  if (crashing_(&w->crashes))
    dprintf(STDERR_FILENO, "herald: the window keeps crashing, no popups until "
                           "the center opens\n");
  else
    report("start the window", start_(w));
  return HANDLED;
}

static int start_(struct window* w)
{
  int ends[2];
  if (socketpair(AF_UNIX, SOCK_STREAM | SOCK_CLOEXEC, 0, ends) < 0)
    return -errno;
  w->line = ends[0];
  int rc = spawn_(w, ends[1]);
  close(ends[1]);
  if (rc >= 0)
    rc = sd_event_add_io(w->setup.event, &w->source, w->line, EPOLLIN, ready_,
                         w);
  if (rc < 0)
    stop_(w);
  return rc;
}

void window_open(struct window* window, struct window_setup setup)
{
  *window = (struct window){.setup = setup, .line = -1};
  report("start the window", start_(window));
}

void window_close(struct window* window)
{
  stop_(window);
}

int window_wake(struct window* window)
{
  if (window->pid)
    return 0;
  window->crashes = (struct crashes){0};
  return start_(window);
}

static int queue_(struct window* w, const char* line)
{
  const size_t size = strlen(line);
  if (size > MAX_UNSENT - w->unsent_size) {
    // the event loop sees the line close and starts a new one
    kill(w->pid, SIGKILL);
    return -ENOBUFS;
  }
  char* unsent = realloc(w->unsent, w->unsent_size + size);
  if (!unsent)
    return -ENOMEM;
  mempcpy(unsent + w->unsent_size, line, size);
  w->unsent = unsent;
  w->unsent_size += size;
  return sd_event_source_set_io_events(w->source, EPOLLIN | EPOLLOUT);
}

void window_send(struct window* window, const char* line)
{
  if (window->pid)
    report("queue a message for the window", queue_(window, line));
}
