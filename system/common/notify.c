#include "notify.h"

#include <errno.h>
#include <poll.h>
#include <signal.h>
#include <spawn.h>
#include <stdint.h>
#include <stdio.h>
#include <stdlib.h>
#include <string.h>
#include <sys/pidfd.h>
#include <sys/wait.h>
#include <unistd.h>

static char* escape_(const char* text)
{
  const size_t length = strlen(text);
  if (length > (SIZE_MAX - 1) / 5)
    return NULL;
  char* body = malloc(length * 5 + 1);
  if (!body)
    return NULL;
  char* out = body;
  for (; *text; ++text) {
    switch (*text) {
      case '&':
        out = stpcpy(out, "&amp;");
        break;
      case '<':
        out = stpcpy(out, "&lt;");
        break;
      case '>':
        out = stpcpy(out, "&gt;");
        break;
      default:
        *out++ = *text;
    }
  }
  *out = 0;
  return body;
}

int start_notice(struct notification n)
{
  char* body = escape_(n.body);
  if (!body)
    return -ENOMEM;
  char* hint = NULL;
  char* lifetime = NULL;
  int result = -ENOMEM;
  if (asprintf(&hint, "string:x-canonical-private-synchronous:osyx.%s.%s",
               n.app, n.tag) < 0)
    goto body_done;
  if (asprintf(&lifetime, "%u", n.seconds * 1000) < 0)
    goto hint_done;
  char* const args[] = {"/usr/bin/notify-send",
                        "-a",
                        n.app,
                        "-h",
                        hint,
                        "-t",
                        lifetime,
                        "-u",
                        n.urgent ? "critical" : "normal",
                        "-h",
                        n.transient ? "boolean:transient:true"
                                    : "boolean:transient:false",
                        "--",
                        n.app,
                        body,
                        NULL};
  pid_t child;
  const int error = posix_spawn(&child, args[0], NULL, NULL, args, environ);
  result = error ? -error : child;
  free(lifetime);
hint_done:
  free(hint);
body_done:
  free(body);
  return result;
}

enum delivery finish_notice(pid_t child, bool expired)
{
  if (expired)
    kill(child, SIGKILL);
  int status;
  pid_t waited;
  do {
    waited = waitpid(child, &status, 0);
  } while (waited < 0 && errno == EINTR);
  if (waited < 0)
    perror("wait for notify-send");
  else if (WIFSIGNALED(status))
    dprintf(STDERR_FILENO, "notify-send: signal %d\n", WTERMSIG(status));
  else if (WEXITSTATUS(status))
    dprintf(STDERR_FILENO, "notify-send: exit %d\n", WEXITSTATUS(status));
  else
    return DELIVERED;
  return DELIVERY_FAILED;
}

enum delivery send_notice(struct notification notice)
{
  const int child = start_notice(notice);
  if (child < 0) {
    dprintf(STDERR_FILENO, "notify-send: %s\n", strerror(-child));
    return DELIVERY_FAILED;
  }
  struct pollfd p = {.fd = pidfd_open(child, 0), .events = POLLIN};
  const enum delivery result =
      finish_notice(child, p.fd < 0 || poll(&p, 1, 2000) <= 0);
  if (p.fd >= 0)
    close(p.fd);
  return result;
}
