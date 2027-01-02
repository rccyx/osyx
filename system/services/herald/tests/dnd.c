#include "dnd.h"

#include "check.h"

static const struct dnd_types TYPES = {
    .items = {{.name = "work", .allow = {"asryx", "Clock"}, .allowed = 2}},
    .count = 1};

static bool allows_(const char* active, char* app)
{
  const struct card card = {.app = app};
  return dnd_allows((struct dnd){&TYPES, active}, &card);
}

static void off_lets_everything_through_(void)
{
  check(allows_("off", "chat"));
}

static void a_type_only_lets_its_own_apps_through_(void)
{
  check(allows_("work", "asryx"));
  check(!allows_("work", "chat"));
  check(!allows_("work", "clock 2"));
}

static void capitals_do_not_matter_(void)
{
  check(allows_("work", "clock"));
  check(allows_("work", "ASRYX"));
}

static void plain_do_not_disturb_and_a_deleted_type_let_nobody_through_(void)
{
  check(!allows_("on", "clock"));
  check(!allows_("gym", "clock"));
}

static void what_is_urgent_always_gets_through_(void)
{
  const struct card card = {.app = "chat", .urgent = true};
  check(dnd_allows((struct dnd){&TYPES, "work"}, &card));
  check(dnd_allows((struct dnd){&TYPES, "on"}, &card));
}

int main(void)
{
  off_lets_everything_through_();
  a_type_only_lets_its_own_apps_through_();
  capitals_do_not_matter_();
  plain_do_not_disturb_and_a_deleted_type_let_nobody_through_();
  what_is_urgent_always_gets_through_();
}
