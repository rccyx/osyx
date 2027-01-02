#include "daemon.h"

#include "../../../common/notify.h"
#include "notify.h"
#include "options.h"
#include "process.h"
#include "sync/sync.h"
#include "watch.h"

#include <errno.h>
#include <poll.h>
#include <signal.h>
#include <stdlib.h>
#include <string.h>
#include <sys/stat.h>
#include <time.h>

#define RETRY_SECONDS 30

static volatile sig_atomic_t stop_requested;

struct daemon_state
{
  struct store store;
  struct watcher watcher;
  struct reporting notices;
  struct settings settings;
  struct timespec deadline;
};

static void request_stop_(int signal_number)
{
  (void)signal_number;
  stop_requested = 1;
  cancel_processes();
}

static bool install_signals_(void)
{
  struct sigaction action = {.sa_handler = request_stop_};
  return sigemptyset(&action.sa_mask) == 0 &&
         sigaction(SIGTERM, &action, NULL) == 0 &&
         sigaction(SIGINT, &action, NULL) == 0;
}

static bool same_root_(const char* path, int fd)
{
  struct stat current, opened;
  return lstat(path, &current) == 0 && fstat(fd, &opened) == 0 &&
         S_ISDIR(current.st_mode) && current.st_dev == opened.st_dev &&
         current.st_ino == opened.st_ino;
}

static int retry_timeout_ms_(const struct daemon_state* daemon)
{
  if (!daemon->notices.previous || !daemon->settings.enabled)
    return -1;
  struct timespec now;
  if (clock_gettime(CLOCK_MONOTONIC, &now) < 0)
    return 0;
  long seconds = daemon->deadline.tv_sec - now.tv_sec;
  long nanos = daemon->deadline.tv_nsec - now.tv_nsec;
  long millis = seconds * 1000 + nanos / 1000000;
  return millis > 0 ? (int)millis : 0;
}

static bool marker_changed_(const struct paths* paths)
{
  for (size_t i = 0; i < paths->count; i++)
    if (!strcmp(paths->items[i], ".gpg-id"))
      return true;
  return false;
}

static enum failure rebuild_watches_(struct daemon_state* daemon)
{
  // subscribe before scanning so writes during the scan stay queued
  struct watcher next;
  if (!watcher_open(&next, daemon->store.root)) {
    io_failure("rebuild inotify watches");
    return STOPPED;
  }
  watcher_close(&daemon->watcher);
  daemon->watcher = next;
  return SUCCESS;
}

static enum failure prepare_scan_(struct daemon_state* daemon,
                                  struct changes* changes)
{
  if (changes->full && rebuild_watches_(daemon))
    return STOPPED;
  struct repository* repo = &daemon->store.repo;
  const enum failure failure = repository_refresh(repo);
  if (failure)
    return failure;
  const bool new_head =
      repo->head && (!repo->audited || strcmp(repo->head, repo->audited));
  const bool interrupted = daemon->notices.previous != SUCCESS &&
                           daemon->notices.previous != PUSH_FAILED &&
                           daemon->notices.previous != PARTIAL_SYNC;
  if (new_head || interrupted || marker_changed_(&changes->paths))
    changes->full = true;
  if (!inspection_home())
    return io_failure("prepare gpg inspection home");
  return SUCCESS;
}

static enum failure synchronize_(struct daemon_state* daemon,
                                 struct changes* changes)
{
  enum failure failure = prepare_scan_(daemon, changes);
  if (failure)
    return failure;
  daemon->store.rejected = (struct rejections){0};
  failure = reconcile(&daemon->store, changes);
  notify_rejected(&daemon->store, &daemon->notices);
  daemon->store.rejected.path = NULL;
  if (failure)
    return failure;
  struct repository* repo = &daemon->store.repo;
  bool pushed = repo->pending && repo->head;
  if (pushed) {
    failure = repository_push(repo);
    if (failure)
      return failure;
  }
  if (daemon->store.unresolved_count)
    return PARTIAL_SYNC;
  if (pushed && !daemon->notices.previous)
    notify_success(&daemon->notices.options);
  return SUCCESS;
}

static enum failure schedule_retry_(struct daemon_state* daemon,
                                    enum failure failure)
{
  if (failure == STOPPED)
    return STOPPED;
  if (failure && (!daemon->notices.previous || retry_timeout_ms_(daemon) == 0))
  {
    if (clock_gettime(CLOCK_MONOTONIC, &daemon->deadline) < 0)
      return io_failure("schedule retry");
    daemon->deadline.tv_sec += RETRY_SECONDS;
  }
  notify_state(&daemon->notices, failure);
  daemon->notices.previous = failure;
  return SUCCESS;
}

static enum failure process_changes_(struct daemon_state* daemon,
                                     struct changes* changes)
{
  changes->retry = retry_timeout_ms_(daemon) == 0;
  if (!changes->full && !changes->paths.count && !changes->retry)
    return SUCCESS;
  enum failure failure = synchronize_(daemon, changes);
  return schedule_retry_(daemon, failure);
}

static void accept_(struct settings_status status)
{
  settings_log("secrets-sync", status);
  if (status.problem) {
    // it already says in the journal why a card didn't show
    const enum delivery sent = send_notice(settings_notice(status));
    (void)sent;
  }
  free(status.problem);
}

static enum failure await_events_(struct daemon_state* daemon,
                                  struct changes* changes)
{
  struct pollfd inputs[] = {{.fd = daemon->watcher.fd, .events = POLLIN},
                            {.fd = daemon->settings.watch, .events = POLLIN}};
  const int events = poll(inputs, 2, retry_timeout_ms_(daemon));
  if (events < 0)
    return errno == EINTR ? SUCCESS : io_failure("poll inotify");
  if (!events)
    return SUCCESS;
  if (inputs[1].revents)
    accept_(settings_refresh(&daemon->settings));
  if (!inputs[0].revents)
    return SUCCESS;
  if (!(inputs[0].revents & POLLIN))
    return STOPPED;
  return watcher_read(&daemon->watcher, changes) ? SUCCESS
                                                 : io_failure("read inotify");
}

static enum failure monitor_(struct daemon_state* daemon, const char* path)
{
  struct changes changes = {.full = true};
  enum failure failure = SUCCESS;
  while (!stop_requested) {
    if (!same_root_(path, daemon->store.root)) {
      report("secrets directory replaced");
      failure = STOPPED;
      break;
    }
    if (daemon->settings.enabled)
      failure = process_changes_(daemon, &changes);
    free_paths(&changes.paths);
    if (failure || stop_requested)
      break;
    // nothing syncs while it's off, so turning it on looks at every file
    changes.full = !daemon->settings.enabled;
    failure = await_events_(daemon, &changes);
    if (failure)
      break;
  }
  free_paths(&changes.paths);
  return failure;
}

enum failure daemon_loop(int root, const char* path)
{
  // shutdown may have interrupted the last push
  struct daemon_state daemon = {.store.root = root,
                                .store.repo.pending = true,
                                .watcher.fd = -1};
  accept_(
      settings_open(&daemon.settings, sync_section(&daemon.notices.options)));
  enum failure failure = install_signals_() ? monitor_(&daemon, path)
                                            : io_failure("install signals");
  watcher_close(&daemon.watcher);
  store_close(&daemon.store);
  settings_close(&daemon.settings);
  return failure;
}
