#include "probe.h"

#include <arpa/inet.h>
#include <errno.h>
#include <stdio.h>
#include <string.h>
#include <unistd.h>

void probe_stop(struct probe* probe)
{
  if (probe->fd >= 0)
    close(probe->fd);
  *probe = (struct probe){.fd = -1};
}

static int connect_(const char* address)
{
  const bool ipv6 = strchr(address, ':') != NULL;
  struct sockaddr_in v4 = {.sin_family = AF_INET, .sin_port = htons(443)};
  struct sockaddr_in6 v6 = {.sin6_family = AF_INET6, .sin6_port = htons(443)};
  const int family = ipv6 ? AF_INET6 : AF_INET;
  void* ip = ipv6 ? (void*)&v6.sin6_addr : (void*)&v4.sin_addr;
  if (inet_pton(family, address, ip) != 1)
    return -EINVAL;
  const int fd = socket(family, SOCK_STREAM | SOCK_NONBLOCK | SOCK_CLOEXEC, 0);
  if (fd < 0)
    return -errno;
  const struct sockaddr* peer = ipv6 ? (const void*)&v6 : (const void*)&v4;
  if (connect(fd, peer, ipv6 ? sizeof(v6) : sizeof(v4)) < 0 &&
      errno != EINPROGRESS)
  {
    const int error = errno;
    close(fd);
    return -error;
  }
  return fd;
}

void probe_step(struct probe* p, struct attempt a)
{
  if (!p->next || (!a.events && p->next > a.now))
    return;
  if (p->fd < 0) {
    const int fd = connect_(destination(a.config, p->target));
    if (fd >= 0) {
      p->fd = fd;
      p->next = a.now + 2000;
      return;
    }
    if (fd == -EMFILE || fd == -ENFILE || fd == -ENOMEM) {
      dprintf(STDERR_FILENO, "probe: %s\n", strerror(-fd));
      p->next = a.now + 10000;
      return;
    }
    probe_result(p, (struct result){false, a.now});
    return;
  }
  int error = 0;
  socklen_t size = sizeof(error);
  const bool success =
      a.events && !getsockopt(p->fd, SOL_SOCKET, SO_ERROR, &error, &size) &&
      !error;
  close(p->fd);
  p->fd = -1;
  probe_result(p, (struct result){success, a.now});
  if (success && !p->confirming)
    p->next = a.now + (instant)a.config->check_every * 1000;
}
