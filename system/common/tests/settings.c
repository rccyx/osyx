#include "settings.h"

#include "check.h"

#include <string.h>
#include <sys/stat.h>

struct values
{
  struct limit warning;
  unsigned wait;
  bool loud;
};

static const struct values DEFAULTS = {.warning = {.above = 80, .seconds = 10},
                                       .wait = 5,
                                       .loud = true};

static const struct option OPTIONS[] = {
    {FIELD(struct values, warning), .kind = HEAT_LIMIT, .range = {30, 150},
     .expects = "has to be like { above = \"80C\", for = \"10s\" }"},
    {FIELD(struct values, wait), .kind = DURATION, .range = {1, 60},
     .expects = "has to be a time from \"1s\" to \"60s\""},
    {FIELD(struct values, loud), .kind = SWITCH}};

static struct section heat_(struct values* values)
{
  return (struct section){.name = "heat",
                          .options = OPTIONS,
                          .count = sizeof(OPTIONS) / sizeof(*OPTIONS),
                          .defaults = &DEFAULTS,
                          .values = values,
                          .size = sizeof(*values)};
}

struct machine
{
  char folder[32];
  struct settings settings;
  struct values values;
};

static void save_(const char* text)
{
  FILE* file = fopen("osyx/system.toml", "w");
  check(file);
  check(fputs(text, file) >= 0);
  check(fclose(file) == 0);
}

static struct settings_status open_(struct machine* machine, const char* text)
{
  *machine = (struct machine){.folder = "/tmp/osyx-settings-XXXXXX"};
  check(mkdtemp(machine->folder));
  check(setenv("XDG_CONFIG_HOME", machine->folder, 1) == 0);
  check(chdir(machine->folder) == 0);
  check(mkdir("osyx", 0700) == 0);
  if (text)
    save_(text);
  return settings_open(&machine->settings, heat_(&machine->values));
}

static void close_(struct machine* machine)
{
  settings_close(&machine->settings);
  unlink("osyx/system.toml");
  check(rmdir("osyx") == 0);
  check(chdir("/") == 0);
  check(rmdir(machine->folder) == 0);
}

static void no_file_means_the_defaults_(void)
{
  struct machine machine;
  check(open_(&machine, NULL).code == SETTINGS_OK);
  check(machine.settings.enabled);
  check(machine.values.wait == 5 && machine.values.loud);
  close_(&machine);
}

static void a_missing_line_keeps_its_default_(void)
{
  struct machine machine;
  check(open_(&machine, "[heat]\nwait = \"20s\"\n\n[usb]\nplugged_in = false\n")
            .code == SETTINGS_OK);
  check(machine.values.wait == 20 && machine.values.loud);
  close_(&machine);
}

static void half_a_limit_keeps_the_other_half_(void)
{
  struct machine machine;
  check(open_(&machine, "[heat]\nwarning = { above = \"194F\" }\n").code ==
        SETTINGS_OK);
  check(machine.values.warning.above == 90);
  check(machine.values.warning.seconds == 10);
  close_(&machine);
}

static void saving_applies_right_away_(void)
{
  struct machine machine;
  check(open_(&machine, "[heat]\nwait = \"20s\"\n").code == SETTINGS_OK);
  save_("[heat]\nenabled = false\nwait = \"30s\"\n");
  check(settings_refresh(&machine.settings).code == SETTINGS_OK);
  check(machine.settings.changed && !machine.settings.enabled);
  check(machine.values.wait == 30);
  // some editors write a new file and move it over the old one
  save_("[heat]\n");
  check(rename("osyx/system.toml", "osyx/.system.toml.new") == 0);
  check(rename("osyx/.system.toml.new", "osyx/system.toml") == 0);
  check(settings_refresh(&machine.settings).code == SETTINGS_OK);
  check(machine.settings.enabled && machine.values.wait == 5);
  close_(&machine);
}

static void other_files_and_sections_change_nothing_(void)
{
  struct machine machine;
  check(open_(&machine, "[heat]\nwait = \"20s\"\n").code == SETTINGS_OK);
  check(settings_refresh(&machine.settings).code == SETTINGS_OK);
  check(!machine.settings.changed);
  save_("[heat]\nwait = \"20s\"\n[disk]\nenabled = false\n");
  check(settings_refresh(&machine.settings).code == SETTINGS_OK);
  check(!machine.settings.changed && machine.settings.enabled);
  close_(&machine);
}

struct mistake
{
  const char *text, *says;
  enum settings_code code;
};

static void a_mistake_is_named_and_the_old_values_stay_(void)
{
  const struct mistake mistakes[] = {
      {"[heat]\nwait = \"5m\"\n",
       "system.toml line 2, wait has to be a time from \"1s\" to \"60s\"",
       SETTINGS_MISTAKEN},
      {"[heat]\nwait = 5\n", "line 2, wait", SETTINGS_MISTAKEN},
      {"[heat]\nwait = \"9s\"\nloud = 1\n",
       "line 3, loud has to be true or false", SETTINGS_MISTAKEN},
      {"[heat]\nwarning = \"90C\"\n",
       "line 2, warning has to be like { above = \"80C\", for = \"10s\" }",
       SETTINGS_MISTAKEN},
      {"[heat]\nwarning = { above = \"90%\" }\n", "line 2, warning",
       SETTINGS_MISTAKEN},
      {"[heat]\nwarning = { over = \"90C\" }\n", "line 2, warning",
       SETTINGS_MISTAKEN},
      {"[heat]\nwiat = \"9s\"\n", "wiat isn't something this section has",
       SETTINGS_MISTAKEN},
      {"heat = 90\n", "heat has to be a section", SETTINGS_MISTAKEN},
      {"[haet]\nwait = \"9s\"\n", "haet isn't a section OSyx knows",
       SETTINGS_BROKEN},
      {"[heat\nwait = \"9s\"\n", "line 1", SETTINGS_BROKEN}};
  struct machine machine;
  check(open_(&machine, "[heat]\nwait = \"20s\"\n").code == SETTINGS_OK);
  for (size_t i = 0; i < sizeof(mistakes) / sizeof(*mistakes); i++) {
    save_(mistakes[i].text);
    const struct settings_status status = settings_refresh(&machine.settings);
    check(status.code == mistakes[i].code);
    check(strstr(status.problem, mistakes[i].says));
    free(status.problem);
    check(!machine.settings.changed);
    check(machine.values.wait == 20 && machine.values.loud);
  }
  close_(&machine);
}

int main(void)
{
  no_file_means_the_defaults_();
  a_missing_line_keeps_its_default_();
  half_a_limit_keeps_the_other_half_();
  saving_applies_right_away_();
  other_files_and_sections_change_nothing_();
  a_mistake_is_named_and_the_old_values_stay_();
}
