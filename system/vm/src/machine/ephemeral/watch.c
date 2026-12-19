#include "machine/ephemeral/watch.h"

#include "machine/domain.h"

#include <errno.h>
#include <signal.h>
#include <stdbool.h>
#include <string.h>
#include <sys/signalfd.h>
#include <unistd.h>

struct waiting
{
  const struct launch* launch;
  bool done;
  bool lost;
};

static int stopped_(virConnectPtr connection, virDomainPtr domain, int event,
                    int detail, void* opaque)
{
  (void)connection;
  (void)detail;
  struct waiting* waiting = opaque;
  if (event == VIR_DOMAIN_EVENT_STOPPED &&
      !strcmp(virDomainGetName(domain), waiting->launch->name))
    waiting->done = true;
  return 0;
}

static void signalled_(int watch, int fd, int events, void* opaque)
{
  (void)watch;
  (void)events;
  struct signalfd_siginfo info;
  ssize_t count;
  do {
    count = read(fd, &info, sizeof info);
  } while (count == (ssize_t)sizeof info);
  ((struct waiting*)opaque)->done = true;
}

static void closed_(virConnectPtr connection, int reason, void* opaque)
{
  (void)connection;
  (void)reason;
  struct waiting* waiting = opaque;
  waiting->done = true;
  waiting->lost = true;
}

// interrupting vm ends the machine instead of killing vm halfway.
static int signals_(void)
{
  sigset_t set;
  sigemptyset(&set);
  sigaddset(&set, SIGINT);
  sigaddset(&set, SIGTERM);
  sigaddset(&set, SIGHUP);
  if (sigprocmask(SIG_BLOCK, &set, NULL))
    return -1;
  return signalfd(-1, &set, SFD_CLOEXEC | SFD_NONBLOCK);
}

static struct machine_status wait_(struct waiting* waiting)
{
  while (!waiting->done) {
    if (virEventRunDefaultImpl() < 0)
      return domain_failure(MACHINE_LIBVIRT);
  }
  return domain_outcome(waiting->lost ? MACHINE_LOST : MACHINE_OK);
}

// autodestroy ties the machine to this connection, so it can't outlive vm
// even when vm itself is killed.
static struct machine_status run_(virConnectPtr connection,
                                  struct waiting* waiting)
{
  if (virConnectRegisterCloseCallback(connection, closed_, waiting, NULL) < 0)
    return domain_failure(MACHINE_LIBVIRT);
  virDomainPtr domain = virDomainCreateXML(connection, waiting->launch->xml,
                                           VIR_DOMAIN_START_AUTODESTROY);
  const struct machine_status status =
      domain ? wait_(waiting) : domain_failure(MACHINE_LIBVIRT);
  if (domain && virDomainIsActive(domain) == 1)
    virDomainDestroy(domain);
  if (domain)
    virDomainFree(domain);
  virConnectUnregisterCloseCallback(connection, closed_);
  return status;
}

struct machine_status watch_run(virConnectPtr connection,
                                const struct launch* launch)
{
  struct waiting waiting = {.launch = launch};
  const int signals = signals_();
  if (signals < 0)
    return (struct machine_status){.code = MACHINE_SIGNALS,
                                   .cause.errnum = errno};
  // libvirt takes every event callback as one generic type and calls it back
  // with the real one. going through void (*)(void) is the C way to say so.
  const int lifecycle = virConnectDomainEventRegisterAny(
      connection, NULL, VIR_DOMAIN_EVENT_ID_LIFECYCLE,
      VIR_DOMAIN_EVENT_CALLBACK((void (*)(void))stopped_), &waiting, NULL);
  const int handle = lifecycle < 0
                         ? -1
                         : virEventAddHandle(signals, VIR_EVENT_HANDLE_READABLE,
                                             signalled_, &waiting, NULL);
  const struct machine_status status =
      handle < 0 ? domain_failure(MACHINE_LIBVIRT) : run_(connection, &waiting);
  if (handle >= 0)
    virEventRemoveHandle(handle);
  if (lifecycle >= 0)
    virConnectDomainEventDeregisterAny(connection, lifecycle);
  close(signals);
  return status;
}
