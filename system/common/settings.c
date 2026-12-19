#include "settings.h"

#include <arpa/inet.h>
#include <errno.h>
#include <stdio.h>
#include <stdlib.h>
#include <string.h>
#include <unistd.h>

struct settings defaults(void)
{
  return (struct settings){.cpu = true,
                           .memory = true,
                           .input = true,
                           .output = true,
                           .connected = true,
                           .disconnected = true,
                           .vpn_connected = true,
                           .vpn_disconnected = true,
                           .power = true,
                           .unstable = true,
                           .probes = true,
                           .internal = true,
                           .hubs = true,
                           .recovery = true,
                           .interval = 10,
                           .threshold = 80,
                           .rearm = 75,
                           .duration = 10,
                           .levels = {50, 20, 15, 10, 5, 1},
                           .primary = "1.1.1.1",
                           .secondary = "8.8.8.8"};
}

static bool number_(const char* value, unsigned* out)
{
  if (!*value || strspn(value, "0123456789") != strlen(value))
    return false;
  const unsigned long n = strtoul(value, NULL, 10);
  if (!n || n > 3600)
    return false;
  *out = (unsigned)n;
  return true;
}

static bool levels_(char* value, unsigned* levels)
{
  unsigned previous = 101;
  size_t count = 0;
  char* item;
  while ((item = strsep(&value, ","))) {
    unsigned n;
    if (count == 16 || !number_(item, &n) || n >= previous)
      return false;
    levels[count++] = n;
    previous = n;
  }
  while (count < 16)
    levels[count++] = 0;
  return true;
}

static bool address_(const char* value, char* out)
{
  struct in6_addr ip;
  if (inet_pton(AF_INET, value, &ip) != 1 &&
      inet_pton(AF_INET6, value, &ip) != 1)
    return false;
  if (strlen(value) >= INET6_ADDRSTRLEN)
    return false;
  stpcpy(out, value);
  return true;
}

struct entry
{
  const char* name;
  char* value;
  const char* service;
};

static bool option_(struct settings* s, struct entry e)
{
  const struct
  {
    const char* name;
    const char* services;
    bool* flag;
  } flags[] = {{"notify_cpu", "pressure", &s->cpu},
               {"notify_memory", "pressure", &s->memory},
               {"notify_input", "audio", &s->input},
               {"notify_output", "audio", &s->output},
               {"notify_connected", "network usb", &s->connected},
               {"notify_disconnected", "network usb", &s->disconnected},
               {"notify_vpn_connected", "network", &s->vpn_connected},
               {"notify_vpn_disconnected", "network", &s->vpn_disconnected},
               {"notify_power", "battery", &s->power},
               {"notify_unstable", "network battery", &s->unstable},
               {"probe_enabled", "network", &s->probes},
               {"ignore_internal", "usb", &s->internal},
               {"ignore_hubs", "usb", &s->hubs},
               {"notify_success", "secrets-sync", &s->success},
               {"notify_recovery", "secrets-sync", &s->recovery}};
  for (size_t i = 0; i < sizeof(flags) / sizeof(*flags); ++i) {
    if (strcmp(e.name, flags[i].name) || !strstr(flags[i].services, e.service))
      continue;
    if (strcmp(e.value, "true") && strcmp(e.value, "false"))
      return false;
    *flags[i].flag = !strcmp(e.value, "true");
    return true;
  }
  return false;
}

static bool exclusions_(const char* list)
{
  if (!*list)
    return true;
  while (*list) {
    const size_t digits = strspn(list, "0123456789abcdefABCDEF");
    if (digits != 4 || list[4] != ':')
      return false;
    list += 5;
    if (strspn(list, "0123456789abcdefABCDEF") != 4)
      return false;
    list += 4;
    if (!*list)
      return true;
    if (*list++ != ',')
      return false;
  }
  return false;
}

static bool set_(struct settings* s, struct entry e)
{
  if (!strcmp(e.service, "network")) {
    if (!strcmp(e.name, "probe_interval"))
      return number_(e.value, &s->interval);
    if (!strcmp(e.name, "primary"))
      return address_(e.value, s->primary);
    if (!strcmp(e.name, "secondary"))
      return address_(e.value, s->secondary);
    if (!strcmp(e.name, "tunnel_target"))
      return address_(e.value, s->private_ip);
  }
  if (!strcmp(e.service, "heat")) {
    if (!strcmp(e.name, "threshold"))
      return number_(e.value, &s->threshold);
    if (!strcmp(e.name, "rearm_threshold"))
      return number_(e.value, &s->rearm);
    if (!strcmp(e.name, "duration"))
      return number_(e.value, &s->duration);
  }
  if (!strcmp(e.service, "battery") && !strcmp(e.name, "thresholds"))
    return levels_(e.value, s->levels);
  if (!strcmp(e.service, "usb") && !strcmp(e.name, "exclude")) {
    if (!exclusions_(e.value) || strlen(e.value) >= sizeof(s->exclude))
      return false;
    stpcpy(s->exclude, e.value);
    return true;
  }
  return option_(s, e);
}

struct config_file
{
  FILE* stream;
  const char* service;
};

static bool parse_(struct config_file source, struct settings* next)
{
  FILE* file = source.stream;
  struct entry context = {.service = source.service};
  char* line = NULL;
  size_t size = 0;
  bool valid = true;
  ssize_t length;
  while ((length = getline(&line, &size, file)) >= 0) {
    if (memchr(line, 0, (size_t)length)) {
      valid = false;
      break;
    }
    char* end = strpbrk(line, "\r\n");
    if (end)
      *end = 0;
    if (!*line || *line == '#')
      continue;
    char* separator = strchr(line, '=');
    if (!separator) {
      valid = false;
      break;
    }
    *separator = 0;
    context.name = line;
    context.value = separator + 1;
    if (!set_(next, context)) {
      valid = false;
      break;
    }
  }
  free(line);
  return valid && feof(file) && !ferror(file) &&
         next->threshold > next->rearm && next->threshold <= 150 &&
         strcmp(next->primary, next->secondary);
}

void load_settings(const char* service, struct settings* current)
{
  const char* config = getenv("XDG_CONFIG_HOME");
  const bool absolute = config && config[0] == '/';
  const char* base = absolute ? config : getenv("HOME");
  char* path = NULL;
  if (!base || asprintf(&path, "%s%s/osyx/services/%s.conf", base,
                        absolute ? "" : "/.config", service) < 0)
  {
    dprintf(STDERR_FILENO, "%s: can't resolve configuration\n", service);
    return;
  }
  struct settings next = defaults();
  FILE* file = fopen(path, "re");
  if (!file) {
    if (errno == ENOENT)
      *current = next;
    else
      perror(path);
  }
  else {
    if (parse_((struct config_file){file, service}, &next))
      *current = next;
    else
      dprintf(STDERR_FILENO, "%s: invalid settings, keeping previous values\n",
              path);
    fclose(file);
  }
  free(path);
}
