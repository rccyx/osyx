#include "options.h"
#include "policy.h"
#include "session.h"

#include <ctype.h>
#include <errno.h>
#include <pulse/context.h>
#include <pulse/error.h>
#include <pulse/introspect.h>
#include <pulse/mainloop.h>
#include <pulse/subscribe.h>
#include <stdio.h>
#include <stdlib.h>
#include <string.h>
#include <unistd.h>

struct audio
{
  struct session session;
  struct audio_options options;
  struct route input, output;
  pa_context* context;
  unsigned pending;
  bool dirty;
  instant wake;
  int error;
};

static instant deadline_(const struct route* r)
{
  return earlier(r->due, r->changes.quiet_until);
}

// let libpulse own its descriptors and merge its timeout with the session
static int wait_(struct pollfd* fds, unsigned long count, int timeout,
                 void* data)
{
  struct audio* a = data;
  instant deadline = timeout < 0 ? 0 : monotonic_ms() + timeout;
  if (!a->session.sleeping) {
    if (a->wake)
      deadline = earlier(deadline, a->wake);
    else if (!a->pending && !a->dirty)
      deadline = earlier(deadline,
                         earlier(deadline_(&a->input), deadline_(&a->output)));
  }
  const int rc =
      session_wait(&a->session, (struct wait_set){fds, count, deadline});
  if (rc < 0) {
    a->error = rc;
    errno = -rc;
    return -1;
  }
  int ready = 0;
  for (size_t i = 0; i < count; i++)
    if (fds[i].revents)
      ++ready;
  return ready;
}

static void changed_(pa_context* context, pa_subscription_event_type_t type,
                     uint32_t index, void* data)
{
  (void)context;
  (void)type;
  (void)index;
  struct audio* a = data;
  a->dirty = true;
}

struct endpoint
{
  const char* name;
  const char* description;
  const char* port;
  pa_proplist* properties;
};

static void selected_(struct route* route, struct endpoint e)
{
  // the dummy sink appears briefly when PipeWire rebuilds the graph
  if (!e.description || !strcmp(e.name, "auto_null") ||
      !strcmp(e.name, "auto_null.monitor"))
  {
    select_route(route, (struct selection){0});
    return;
  }
  const char* product =
      pa_proplist_gets(e.properties, PA_PROP_DEVICE_PRODUCT_NAME);
  const char* form = pa_proplist_gets(e.properties, PA_PROP_DEVICE_FORM_FACTOR);
  const char* bus = pa_proplist_gets(e.properties, PA_PROP_DEVICE_BUS);
  const bool internal = form && !strcmp(form, "internal");
  const bool external = bus && !strcmp(bus, "usb");
  const char* name = external && product && *product ? product : e.description;
  const bool specific = e.port && *e.port;
  if (internal && specific)
    name = e.port;
  const bool port = specific && !strcasestr(name, e.port);
  char* label = NULL;
  const int length =
      asprintf(&label, "%s%s%s", name, port ? ", " : "", port ? e.port : "");
  if (length < 0) {
    perror("audio: format device");
    return;
  }
  for (char* p = label; *p; p++)
    *p = (char)tolower((unsigned char)*p);
  select_route(route, (struct selection){label, monotonic_ms()});
  free(label);
}

static void sink_(pa_context* context, const pa_sink_info* info, int end,
                  void* data)
{
  (void)context;
  struct audio* a = data;
  if (end)
    --a->pending;
  if (end < 0)
    select_route(&a->output, (struct selection){0});
  if (info)
    selected_(
        &a->output,
        (struct endpoint){info->name, info->description,
                          info->active_port && info->active_port->type !=
                                                   PA_DEVICE_PORT_TYPE_ANALOG
                              ? info->active_port->description
                              : NULL,
                          info->proplist});
}

static void source_(pa_context* context, const pa_source_info* info, int end,
                    void* data)
{
  (void)context;
  struct audio* a = data;
  if (end)
    --a->pending;
  if (end < 0 || (info && info->monitor_of_sink != PA_INVALID_INDEX))
    select_route(&a->input, (struct selection){0});
  else if (info)
    selected_(&a->input, (struct endpoint){
                             info->name, info->description,
                             info->active_port && info->active_port->type !=
                                                      PA_DEVICE_PORT_TYPE_ANALOG
                                 ? info->active_port->description
                                 : NULL,
                             info->proplist});
}

static void track_(struct audio* a, pa_operation* op)
{
  if (!op) {
    a->error = -EIO;
    return;
  }
  ++a->pending;
  pa_operation_unref(op);
}

static void server_(pa_context* context, const pa_server_info* info, void* data)
{
  struct audio* a = data;
  --a->pending;
  if (!info) {
    a->error = -EIO;
    return;
  }
  if (info->default_sink_name)
    track_(a, pa_context_get_sink_info_by_name(context, info->default_sink_name,
                                               sink_, a));
  else
    select_route(&a->output, (struct selection){0});
  if (info->default_source_name)
    track_(a, pa_context_get_source_info_by_name(
                  context, info->default_source_name, source_, a));
  else
    select_route(&a->input, (struct selection){0});
}

static void subscribed_(pa_context* context, int success, void* data)
{
  (void)context;
  struct audio* a = data;
  --a->pending;
  if (!success)
    a->error = -EIO;
  a->dirty = true;
}

static void report_(struct audio* a, instant now)
{
  const bool input = changed_route(&a->input, now) && a->options.microphone;
  const bool output = changed_route(&a->output, now) && a->options.speaker;
  if (!input && !output)
    return;
  char* body = NULL;
  int length;
  if (input && output && !strcmp(a->input.current, a->output.current))
    length =
        asprintf(&body, "input and output switched to %s", a->input.current);
  else
    length = asprintf(
        &body, "%s%s%s%s%s", output ? "output switched to " : "",
        output ? a->output.current : "", output && input ? "\n" : "",
        input ? "input switched to " : "", input ? a->input.current : "");
  if (length < 0) {
    perror("audio: format notice");
    return;
  }
  session_notify(&a->session, (struct notification){.app = "audio",
                                                    .body = body,
                                                    .tag = "route",
                                                    .seconds = 3,
                                                    .transient = true});
  free(body);
}

static void refresh_(struct audio* a)
{
  const instant now = monotonic_ms();
  if (a->session.resumed) {
    a->wake = now + 5000;
    a->dirty = true;
    select_route(&a->input, (struct selection){0});
    select_route(&a->output, (struct selection){0});
  }
  if (a->session.sleeping || now < a->wake || a->pending)
    return;
  a->wake = 0;
  if (a->dirty) {
    a->dirty = false;
    track_(a, pa_context_get_server_info(a->context, server_, a));
  }
  else
    report_(a, now);
}

static int run_(struct audio* a, pa_mainloop* loop)
{
  pa_mainloop_set_poll_func(loop, wait_, a);
  pa_context* context = a->context;
  if (pa_context_connect(context, NULL, PA_CONTEXT_NOAUTOSPAWN, NULL) < 0)
    return -ECONNREFUSED;
  bool subscribed = false;
  while (!a->error) {
    if (pa_mainloop_iterate(loop, 1, NULL) < 0)
      return a->error ? a->error : -EIO;
    const pa_context_state_t state = pa_context_get_state(context);
    if (!PA_CONTEXT_IS_GOOD(state))
      return -ECONNRESET;
    if (state != PA_CONTEXT_READY)
      continue;
    if (!subscribed) {
      pa_context_set_subscribe_callback(context, changed_, a);
      track_(a, pa_context_subscribe(context,
                                     PA_SUBSCRIPTION_MASK_SERVER |
                                         PA_SUBSCRIPTION_MASK_SINK |
                                         PA_SUBSCRIPTION_MASK_SOURCE,
                                     subscribed_, a));
      subscribed = true;
    }
    refresh_(a);
  }
  return a->error;
}

int main(void)
{
  struct audio a = {0};
  int rc = session_open(&a.session, audio_section(&a.options));
  if (rc >= 0) {
    pa_mainloop* loop = pa_mainloop_new();
    rc = -ENOMEM;
    if (loop) {
      a.context = pa_context_new(pa_mainloop_get_api(loop), "osyx audio");
      if (a.context) {
        rc = run_(&a, loop);
        if (rc < 0)
          dprintf(STDERR_FILENO, "audio: %s\n",
                  pa_strerror(pa_context_errno(a.context)));
        pa_context_disconnect(a.context);
        pa_context_unref(a.context);
      }
      pa_mainloop_free(loop);
    }
  }
  return session_close(&a.session, rc);
}
