#include "watch.h"

#include <errno.h>
#include <fcntl.h>
#include <stdio.h>
#include <stdlib.h>
#include <string.h>
#include <sys/inotify.h>
#include <sys/stat.h>
#include <unistd.h>

static const char* prefix_for_(const struct watcher* watcher, int wd)
{
  for (size_t i = 0; i < watcher->count; i++)
    if (watcher->entries[i].wd == wd)
      return watcher->entries[i].path;
  return NULL;
}

static bool register_directory_(void* context, struct directory directory)
{
  struct watcher* watcher = context;
  char* source = NULL;
  if (asprintf(&source, "/proc/self/fd/%d", directory.fd) < 0)
    return false;
  int wd =
      inotify_add_watch(watcher->fd, source,
                        IN_CLOSE_WRITE | IN_MOVED_TO | IN_MOVED_FROM |
                            IN_DELETE | IN_CREATE | IN_ATTRIB | IN_DELETE_SELF |
                            IN_MOVE_SELF | IN_ONLYDIR | IN_EXCL_UNLINK);
  free(source);
  if (wd < 0)
    return false;
  if (prefix_for_(watcher, wd)) {
    errno = ELOOP;
    return false;
  }
  struct watch_entry* entries =
      reallocarray(watcher->entries, watcher->count + 1, sizeof(*entries));
  if (!entries)
    return false;
  watcher->entries = entries;
  char* path = strdup(directory.prefix);
  if (!path)
    return false;
  entries[watcher->count++] = (struct watch_entry){.wd = wd, .path = path};
  return true;
}

bool watcher_open(struct watcher* watcher, int root)
{
  *watcher = (struct watcher){.fd = inotify_init1(IN_CLOEXEC | IN_NONBLOCK)};
  if (watcher->fd < 0)
    return false;
  if (traverse(root, (struct traversal){.enter = register_directory_,
                                        .context = watcher}))
    return true;
  watcher_close(watcher);
  return false;
}

void watcher_close(struct watcher* watcher)
{
  if (watcher->fd >= 0)
    close(watcher->fd);
  for (size_t i = 0; i < watcher->count; i++)
    free(watcher->entries[i].path);
  free(watcher->entries);
  *watcher = (struct watcher){.fd = -1};
}

struct event
{
  const struct inotify_event* raw;
  const char* prefix;
};

static bool queue_file_(struct event event, struct paths* paths)
{
  const char* name = event.raw->name;
  char* path = *event.prefix ? join(event.prefix, name) : strdup(name);
  if (!path)
    return false;
  // regular writes become eligible at close, never at creation
  bool ready = true;
  if (event.raw->mask & IN_CREATE) {
    struct stat st;
    ready = lstat(path, &st) == 0 && !S_ISREG(st.st_mode);
  }
  bool ok = !ready || add_path(paths, path);
  free(path);
  return ok;
}

static bool handle_named_event_(struct event event, struct changes* changes)
{
  const struct inotify_event* raw = event.raw;
  if (!raw->len)
    return true;
  if (!strcmp(raw->name, ".git"))
    return true;
  if (raw->mask & IN_ISDIR) {
    changes->full = true;
    return true;
  }
  return queue_file_(event, &changes->paths);
}

static bool handle_event_(struct event event, struct changes* changes)
{
  const struct inotify_event* raw = event.raw;
  if (!event.prefix || (raw->mask & IN_Q_OVERFLOW)) {
    changes->full = true;
    return true;
  }
  if (raw->mask & (IN_DELETE_SELF | IN_MOVE_SELF | IN_IGNORED)) {
    if (!*event.prefix) {
      errno = ESTALE;
      return false;
    }
    changes->full = true;
    return true;
  }
  return handle_named_event_(event, changes);
}

bool watcher_read(struct watcher* watcher, struct changes* changes)
{
  _Alignas(struct inotify_event) char buffer[65536];
  ssize_t count = read(watcher->fd, buffer, sizeof(buffer));
  if (count < 0)
    return errno == EAGAIN || errno == EINTR;
  for (size_t offset = 0; offset < (size_t)count;) {
    const struct inotify_event* raw = (const void*)(buffer + offset);
    offset += sizeof(*raw) + raw->len;
    struct event event = {raw, prefix_for_(watcher, raw->wd)};
    if (!handle_event_(event, changes))
      return false;
  }
  return true;
}
