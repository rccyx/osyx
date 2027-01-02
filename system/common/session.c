#include "session.h"

#include "callback.h"

#include <errno.h>
#include <stdio.h>
#include <stdlib.h>
#include <string.h>
#include <sys/pidfd.h>
#include <time.h>
#include <unistd.h>

instant monotonic_ms(void)
{
  struct timespec now;
  if (clock_gettime(CLOCK_MONOTONIC, &now) < 0) {
    perror("read monotonic clock");
    abort();
  }
  return now.tv_sec * 1000 + now.tv_nsec / 1000000;
}

static void rest_(struct session* session)
{
  const bool sleeping = session->suspended || !session->settings.enabled;
  if (session->sleeping && !sleeping)
    session->resumed = true;
  session->sleeping = sleeping;
}

static int sleep_changed_(sd_bus_message* msg, void* data, sd_bus_error* error)
{
  (void)error;
  struct session* session = data;
  int suspended;
  const int rc = sd_bus_message_read(msg, "b", &suspended);
  if (rc <= 0)
    return rc;
  session->suspended = suspended != 0;
  rest_(session);
  return HANDLED;
}

static void accept_(struct session* session, struct settings_status status)
{
  settings_log(session->service, status);
  if (status.problem)
    session_notify(session, settings_notice(status));
  free(status.problem);
  session->reload = session->settings.changed;
  rest_(session);
}

int session_open(struct session* session, struct section section)
{
  *session = (struct session){.service = section.name};
  accept_(session, settings_open(&session->settings, section));
  const int rc = sd_bus_open_system(&session->bus);
  if (rc < 0)
    return rc;
  return sd_bus_match_signal(session->bus, NULL, "org.freedesktop.login1",
                             "/org/freedesktop/login1",
                             "org.freedesktop.login1.Manager",
                             "PrepareForSleep", sleep_changed_, session);
}

// USB inventory can move during enumeration. keep a receipt instead of a
// pointer into the inventory while notify-send is running.
void session_reconcile(const struct session* session, struct activity* activity)
{
  if (!activity->receipt)
    return;
  for (size_t i = 0; i < MAX_NOTICES; i++) {
    if (session->finished[i].pid != activity->receipt)
      continue;
    if (session->finished[i].result == DELIVERY_FAILED)
      activity->announced = activity->previous;
    activity->receipt = 0;
    return;
  }
}

static void undo_(struct activity* activity)
{
  if (activity)
    activity->announced = activity->previous;
}

void session_notify(struct session* s, struct notification notice)
{
  size_t slot = 0;
  while (slot < MAX_NOTICES && s->children[slot].pid)
    slot++;
  if (slot == MAX_NOTICES) {
    dprintf(STDERR_FILENO, "notify-send: too many pending banners\n");
    return;
  }
  const int pid = start_notice(notice);
  if (pid < 0) {
    undo_(notice.activity);
    dprintf(STDERR_FILENO, "notify-send: %s\n", strerror(-pid));
    return;
  }
  const int fd = pidfd_open(pid, 0);
  if (fd < 0) {
    perror("notify-send: pidfd_open");
    if (finish_notice(pid, true) == DELIVERY_FAILED)
      undo_(notice.activity);
    return;
  }
  if (notice.activity)
    notice.activity->receipt = pid;
  s->children[slot].pid = pid;
  s->children[slot].fd = fd;
  s->children[slot].deadline = monotonic_ms() + 2000;
}

static void reap_(struct session* s, const struct pollfd* children)
{
  const instant now = monotonic_ms();
  for (size_t i = 0; i < MAX_NOTICES; i++) {
    s->finished[i].pid = 0;
    if (!s->children[i].pid)
      continue;
    if (!children[i].revents && now < s->children[i].deadline)
      continue;
    s->finished[i].pid = s->children[i].pid;
    s->finished[i].result =
        finish_notice(s->children[i].pid, !children[i].revents);
    close(s->children[i].fd);
    s->children[i].pid = 0;
  }
}

static int drain_(sd_bus* bus)
{
  int rc;
  do {
    rc = sd_bus_process(bus, NULL);
  } while (rc > 0);
  return rc;
}

// where each thing to wait for sits in the poll set
enum
{
  SYSTEM_BUS,
  SETTINGS_FILE,
  DESKTOP_BUS,
  CHILDREN,
  INPUTS = CHILDREN + MAX_NOTICES,
  MAX_INPUTS = 32
};

struct wait
{
  struct pollfd fds[INPUTS + MAX_INPUTS];
  instant deadline;
};

struct line
{
  sd_bus* bus;
  size_t slot;
};

static int add_bus_(struct wait* wait, struct line line)
{
  const int fd = sd_bus_get_fd(line.bus);
  if (fd < 0)
    return fd;
  const int events = sd_bus_get_events(line.bus);
  if (events < 0)
    return events;
  uint64_t usec;
  const int rc = sd_bus_get_timeout(line.bus, &usec);
  if (rc < 0)
    return rc;
  wait->fds[line.slot] = (struct pollfd){.fd = fd, .events = (short)events};
  // sd-bus returns an absolute monotonic timestamp, including zero for ready
  if (usec != UINT64_MAX)
    wait->deadline = earlier(wait->deadline, usec ? (instant)(usec / 1000) : 1);
  return 0;
}

static int prepare_(const struct session* s, struct wait* wait)
{
  int rc = add_bus_(wait, (struct line){s->bus, SYSTEM_BUS});
  wait->fds[DESKTOP_BUS].fd = -1;
  if (rc >= 0 && s->warning.bus)
    rc = add_bus_(wait, (struct line){s->warning.bus, DESKTOP_BUS});
  wait->fds[SETTINGS_FILE] =
      (struct pollfd){.fd = s->settings.watch, .events = POLLIN};
  for (size_t i = 0; i < MAX_NOTICES; i++) {
    const bool active = s->children[i].pid != 0;
    wait->fds[CHILDREN + i] =
        (struct pollfd){.fd = active ? s->children[i].fd : -1,
                        .events = POLLIN};
    if (active)
      wait->deadline = earlier(wait->deadline, s->children[i].deadline);
  }
  return rc;
}

static int poll_(struct wait* wait, size_t inputs)
{
  const instant left = wait->deadline - monotonic_ms();
  struct timespec delay = {0};
  if (left > 0) {
    delay.tv_sec = left / 1000;
    delay.tv_nsec = left % 1000 * 1000000;
  }
  const int rc =
      ppoll(wait->fds, INPUTS + inputs, wait->deadline ? &delay : NULL, NULL);
  return rc < 0 && errno != EINTR ? -errno : 0;
}

static int hear_desktop_(struct session* s)
{
  if (!s->warning.bus)
    return 0;
  const int rc = sd_bus_process(s->warning.bus, NULL);
  if (rc <= 0)
    return rc;
  s->desktop_changed = true;
  return drain_(s->warning.bus);
}

int session_wait(struct session* s, struct wait_set set)
{
  if (set.count > MAX_INPUTS)
    return -E2BIG;
  s->desktop_changed = false;
  s->resumed = false;
  s->reload = false;
  // a warning that waits for an answer can only be cleared after it
  if (!s->settings.enabled)
    warning_update(&s->warning, (struct warning_event){0});
  struct wait wait = {.deadline = set.deadline};
  for (size_t i = 0; i < set.count; i++)
    wait.fds[INPUTS + i] = set.inputs[i];
  int rc = prepare_(s, &wait);
  if (rc >= 0)
    rc = poll_(&wait, set.count);
  if (rc < 0)
    return rc;
  reap_(s, wait.fds + CHILDREN);
  if (wait.fds[SETTINGS_FILE].revents)
    accept_(s, settings_refresh(&s->settings));
  for (size_t i = 0; i < set.count; i++)
    set.inputs[i].revents = wait.fds[INPUTS + i].revents;
  rc = hear_desktop_(s);
  return rc < 0 ? rc : drain_(s->bus);
}

int session_close(struct session* s, int error)
{
  if (error < 0)
    dprintf(STDERR_FILENO, "%s: %s\n", s->service, strerror(-error));
  for (size_t i = 0; i < MAX_NOTICES; i++)
    if (s->children[i].pid) {
      s->finished[i].result = finish_notice(s->children[i].pid, true);
      close(s->children[i].fd);
    }
  settings_close(&s->settings);
  sd_bus_unref(s->warning.bus);
  sd_bus_unref(s->bus);
  return error < 0 ? EXIT_FAILURE : EXIT_SUCCESS;
}
