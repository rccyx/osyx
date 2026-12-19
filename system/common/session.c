#include "session.h"

#include <errno.h>
#include <signal.h>
#include <stdio.h>
#include <stdlib.h>
#include <string.h>
#include <sys/pidfd.h>
#include <sys/signalfd.h>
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

static int sleep_changed_(sd_bus_message* msg, void* data, sd_bus_error* error)
{
  (void)error;
  struct session* session = data;
  int sleeping;
  const int rc = sd_bus_message_read(msg, "b", &sleeping);
  if (rc <= 0)
    return rc;
  session->sleeping = sleeping != 0;
  session->resumed = !session->sleeping;
  return 0;
}

int session_open(struct session* session, const char* service)
{
  *session = (struct session){.service = service,
                              .signals = -1,
                              .settings = defaults()};
  sigset_t mask;
  sigemptyset(&mask);
  sigaddset(&mask, SIGHUP);
  if (sigprocmask(SIG_BLOCK, &mask, NULL) < 0)
    return -errno;
  session->signals = signalfd(-1, &mask, SFD_NONBLOCK | SFD_CLOEXEC);
  if (session->signals < 0)
    return -errno;
  load_settings(service, &session->settings);
  int rc = sd_bus_open_system(&session->bus);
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

void session_notify(struct session* s, struct notification notice)
{
  for (size_t i = 0; i < MAX_NOTICES; i++) {
    if (s->children[i].pid)
      continue;
    const int pid = start_notice(notice);
    if (pid < 0) {
      if (notice.activity)
        notice.activity->announced = notice.activity->previous;
      dprintf(STDERR_FILENO, "notify-send: %s\n", strerror(-pid));
      return;
    }
    const int fd = pidfd_open(pid, 0);
    if (fd < 0) {
      perror("notify-send: pidfd_open");
      const enum delivery result = finish_notice(pid, true);
      if (notice.activity && result == DELIVERY_FAILED)
        notice.activity->announced = notice.activity->previous;
      return;
    }
    if (notice.activity)
      notice.activity->receipt = pid;
    s->children[i].pid = pid;
    s->children[i].fd = fd;
    s->children[i].deadline = monotonic_ms() + 2000;
    return;
  }
  dprintf(STDERR_FILENO, "notify-send: too many pending banners\n");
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

struct bus_wait
{
  struct pollfd input;
  instant deadline;
};
static int bus_poll_(sd_bus* bus, struct bus_wait* wait)
{
  struct pollfd* p = &wait->input;
  p->fd = sd_bus_get_fd(bus);
  if (p->fd < 0)
    return p->fd;
  const int events = sd_bus_get_events(bus);
  if (events < 0)
    return events;
  p->events = (short)events;
  uint64_t usec;
  const int rc = sd_bus_get_timeout(bus, &usec);
  if (rc < 0)
    return rc;
  // sd-bus returns an absolute monotonic timestamp, including zero for ready
  if (usec != UINT64_MAX)
    wait->deadline = earlier(wait->deadline, usec ? (instant)(usec / 1000) : 1);
  return 0;
}

enum
{
  MAX_INPUTS = 32
};

int session_wait(struct session* s, struct wait_set set)
{
  if (set.count > MAX_INPUTS)
    return -E2BIG;
  struct pollfd fds[3 + MAX_NOTICES + MAX_INPUTS] = {0};
  s->desktop_changed = false;
  s->resumed = false;
  s->reload = false;
  struct bus_wait bus = {.deadline = set.deadline};
  int rc = bus_poll_(s->bus, &bus);
  fds[0] = bus.input;
  set.deadline = bus.deadline;
  if (rc < 0)
    return rc;
  fds[2].fd = -1;
  if (s->warning.bus) {
    rc = bus_poll_(s->warning.bus, &bus);
    if (rc < 0)
      return rc;
    fds[2] = bus.input;
    set.deadline = bus.deadline;
  }
  fds[1] = (struct pollfd){.fd = s->signals, .events = POLLIN};
  for (size_t i = 0; i < MAX_NOTICES; i++) {
    const bool active = s->children[i].pid != 0;
    fds[3 + i] = (struct pollfd){.fd = active ? s->children[i].fd : -1,
                                 .events = POLLIN};
    if (active)
      set.deadline = earlier(set.deadline, s->children[i].deadline);
  }
  const size_t offset = 3 + MAX_NOTICES;
  for (size_t i = 0; i < set.count; i++)
    fds[offset + i] = set.inputs[i];
  const instant left = set.deadline - monotonic_ms();
  struct timespec delay = {0};
  if (left > 0) {
    delay.tv_sec = left / 1000;
    delay.tv_nsec = left % 1000 * 1000000;
  }
  rc = ppoll(fds, offset + set.count, set.deadline ? &delay : NULL, NULL);
  if (rc < 0 && errno != EINTR)
    return -errno;
  reap_(s, fds + 3);
  if (fds[1].revents) {
    struct signalfd_siginfo signal_info;
    if (read(s->signals, &signal_info, sizeof(signal_info)) < 0)
      return -errno;
    load_settings(s->service, &s->settings);
    s->reload = true;
  }
  for (size_t i = 0; i < set.count; i++)
    set.inputs[i].revents = fds[offset + i].revents;
  if (s->warning.bus) {
    rc = sd_bus_process(s->warning.bus, NULL);
    if (rc < 0)
      return rc;
    if (rc > 0) {
      s->desktop_changed = true;
      rc = drain_(s->warning.bus);
      if (rc < 0)
        return rc;
    }
  }
  return drain_(s->bus);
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
  if (s->signals >= 0)
    close(s->signals);
  sd_bus_unref(s->warning.bus);
  sd_bus_unref(s->bus);
  return error < 0 ? EXIT_FAILURE : EXIT_SUCCESS;
}
