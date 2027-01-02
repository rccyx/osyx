#include "policy.h"

#include "check.h"

static void a_machine_that_runs_hot_can_ask_for_other_limits_(void)
{
  struct pressure p = {.limits = {.processor = {60, 40}, .memory = {80, 20}}};
  struct sample s = {.now = 1,
                     .busy = {MEASURED, 60},
                     .available = {MEASURED, 20}};
  assess(&p, s);
  s.now = 20001;
  struct alerts a = assess(&p, s);
  check(!a.cpu && a.memory);
  s.now = 40001;
  a = assess(&p, s);
  check(a.cpu && !a.memory);
}

int main(void)
{
  const struct counters start = {100, 200}, end = {198, 202};
  check(utilization(start, end).percent == 98);
  check(utilization(end, start).status == UNAVAILABLE);
  check(utilization(start, start).status == UNAVAILABLE);
  struct pressure p = {.limits = PRESSURE_DEFAULTS};
  struct sample s = {.now = 1,
                     .busy = {MEASURED, 98},
                     .available = {MEASURED, 5}};
  struct alerts a = assess(&p, s);
  check(!a.cpu && !a.memory);
  s.now = 30000;
  check(!assess(&p, s).memory);
  s.now = 30001;
  check(assess(&p, s).memory);
  s.now = 60001;
  a = assess(&p, s);
  check(a.cpu && !a.memory);
  s.now = 800000;
  a = assess(&p, s);
  check(!a.cpu && !a.memory);
  s = (struct sample){.now = 810000,
                      .available = {MEASURED, 50},
                      .busy = {MEASURED, 0},
                      .waiting = {MEASURED, 0},
                      .reclaim = {MEASURED, 0}};
  assess(&p, s);
  s.now += 60000;
  assess(&p, s);
  s.waiting.percent = 50;
  s.reclaim.percent = 10;
  assess(&p, s);
  s.now += 60000;
  a = assess(&p, s);
  check(a.cpu && a.memory);
  // missing PSI data mustn't count toward a minute of healthy samples.
  s = (struct sample){.now = 1000000,
                      .busy = {MEASURED, 0},
                      .available = {MEASURED, 50}};
  assess(&p, s);
  s.now += 60000;
  assess(&p, s);
  s.busy.percent = 99;
  s.available.percent = 2;
  assess(&p, s);
  s.now += 60000;
  a = assess(&p, s);
  check(!a.cpu && !a.memory);
  p = (struct pressure){.limits = PRESSURE_DEFAULTS};
  s = (struct sample){.now = 100, .busy = {MEASURED, 99}};
  assess(&p, s);
  s.now += 59000;
  s.busy.percent = 96;
  assess(&p, s);
  s.now += 1000;
  s.busy.percent = 99;
  a = assess(&p, s);
  check(!a.cpu && !a.memory);
  a_machine_that_runs_hot_can_ask_for_other_limits_();
}
