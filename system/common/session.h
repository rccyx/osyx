#ifndef SERVICES_SESSION_H
#define SERVICES_SESSION_H
#include "changes.h"
#include "notify.h"
#include "settings.h"
#include "warning.h"

#include <poll.h>
#include <systemd/sd-bus.h>

enum
{
  MAX_NOTICES = 16
};
struct session
{
  sd_bus* bus;
  struct warning warning;
  bool desktop_changed;
  const char* service;
  struct settings settings;
  // the machine sleeps, or the person turned this service off. both mean don't
  // look at anything, and start fresh once it's over
  bool sleeping, resumed;
  bool suspended;
  // the settings are different from the last time around
  bool reload;
  struct
  {
    pid_t pid;
    enum delivery result;
  } finished[MAX_NOTICES];
  struct
  {
    pid_t pid;
    int fd;
    instant deadline;
  } children[MAX_NOTICES];
};

struct wait_set
{
  struct pollfd* inputs;
  size_t count;
  instant deadline;
};

instant monotonic_ms(void);
__attribute__((warn_unused_result)) int session_open(struct session* session,
                                                     struct section section);
__attribute__((warn_unused_result)) int session_wait(struct session* session,
                                                     struct wait_set set);
void session_reconcile(const struct session* session,
                       struct activity* activity);
void session_notify(struct session* session, struct notification notice);
int session_close(struct session* session, int error);
#endif
