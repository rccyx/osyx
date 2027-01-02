#include "policy.h"
#include "profile.h"
#include "session.h"
#include "upower.h"
#include "warning.h"

#include <stdio.h>
#include <stdlib.h>
#include <string.h>
#include <systemd/sd-bus.h>
#include <unistd.h>

static char* power_text_(enum change change,
                         const struct battery_reading* reading)
{
  if (change == UNSTABLE)
    return "power connection unstable, on battery";
  if (change == LOST)
    return "on battery";
  return reading->charging ? "charging" : "power connected";
}

struct sample
{
  struct battery_reading reading;
  enum change change;
  struct battery_state* state;
};

static void restore_(struct session* session, struct sample sample)
{
  struct battery_state* state = sample.state;
  if (!charge_reached(state, sample.reading)) {
    state->retry = 0;
    return;
  }
  if (monotonic_ms() < state->retry)
    return;
  struct mode_error error = {0};
  const int rc = efficiency_restore(session->bus, &error);
  if (rc < 0) {
    if (!state->retry)
      dprintf(STDERR_FILENO, "battery: %s: %s\n", error.operation,
              error.bus.message ? error.bus.message : strerror(-rc));
    state->retry = monotonic_ms() + 60000;
  }
  else {
    state->retry = 0;
    state->charged = true;
  }
  sd_bus_error_free(&error.bus);
}

static void report_(struct session* session, struct sample sample)
{
  struct battery_state* state = sample.state;
  const struct battery_reading reading = sample.reading;
  const enum change change = sample.change;
  restore_(session, sample);
  char* level = battery_update(state, reading);
  const unsigned threshold = battery_warning(state, reading);
  if (threshold) {
    char* text;
    const int length = asprintf(&text, "battery %s, %.0f%% remaining",
                                threshold <= 5    ? "critical"
                                : threshold <= 10 ? "very low"
                                                  : "low",
                                reading.percentage);
    if (length >= 0) {
      warning_update(&session->warning,
                     (struct warning_event){"battery", text, threshold});
      free(text);
    }
    else
      perror("battery: format warning");
    return;
  }
  warning_update(&session->warning, (struct warning_event){0});
  if (reading.mode == BATTERY_ABSENT)
    return;
  const struct battery_options* options = state->options;
  const bool power = options->charger && change != SILENT;
  if (!level && !power)
    return;
  char* source = power ? power_text_(change, &reading) : NULL;
  char* body = NULL;
  const char* message = source ? source : level;
  if (level && !source && !strcmp(level, "battery"))
    message = NULL;
  if (asprintf(&body, "%s%s%.0f%%%s", message ? message : "",
               message ? ", " : "", reading.percentage,
               level ? " remaining" : "") < 0)
  {
    perror("battery: format notice");
    return;
  }
  session_notify(session, (struct notification){
                              .app = "battery",
                              .activity = power ? &state->power : NULL,
                              .body = body,
                              .tag = level ? "level" : "power",
                              .seconds = reading.external && !level ? 3U : 5U});
  free(body);
}

struct monitor
{
  struct session session;
  struct battery_options options;
  bool changed;
};

static int run_(struct monitor* m)
{
  struct session* s = &m->session;
  bool* changed = &m->changed;
  struct battery_state state = {.options = &m->options};
  int rc = upower_subscribe(s->bus, changed);
  instant wake = 0;
  while (rc >= 0) {
    session_reconcile(s, &state.power);
    const instant now = monotonic_ms();
    if (s->desktop_changed || s->reload)
      *changed = true;
    if (s->resumed) {
      wake = now + 2000;
      state.deadline = 0;
      *changed = true;
    }
    instant due = state.deadline
                      ? state.deadline
                      : earlier(state.retry, pending_change(&state.power));
    if (!s->sleeping && now >= wake && (*changed || (due && now >= due))) {
      *changed = false;
      struct battery_reading reading;
      rc = upower_read(s->bus, &reading);
      if (rc < 0)
        return rc;
      if (wake) {
        state.since = now;
        state.deadline = now;
      }
      wake = 0;
      const enum change change =
          power_update(&state, (struct transition){reading.external, now, now});
      if (!state.deadline)
        report_(s, (struct sample){reading, change, &state});
      due = state.deadline ? state.deadline
                           : earlier(state.retry, pending_change(&state.power));
    }
    rc = session_wait(s, (struct wait_set){.deadline = s->sleeping ? 0
                                                       : wake      ? wake
                                                                   : due});
  }
  return rc;
}

int main(void)
{
  struct monitor monitor = {.changed = true};
  int rc = session_open(&monitor.session, battery_section(&monitor.options));
  if (rc >= 0)
    rc = run_(&monitor);
  return session_close(&monitor.session, rc);
}
