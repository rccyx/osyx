#include "arguments.h"

#include <getopt.h> // IWYU pragma: keep
#include <stddef.h>
#include <stdlib.h>
#include <string.h>
#include <unistd.h>

enum
{
  NAME_LIMIT = 64
};

struct options
{
  const char* name;
  const char* iso;
  const char* cpu;
  const char* ram;
  const char* disk;
  bool ephemeral;
};

struct flag
{
  const char* label;
  const char* text;
};

static const struct option LONG_OPTIONS[] = {
    {"name", required_argument, NULL, 'n'},
    {"iso", required_argument, NULL, 'i'},
    {"cpu", required_argument, NULL, 'c'},
    {"ram", required_argument, NULL, 'r'},
    {"disk", required_argument, NULL, 'd'},
    {"ephemeral", no_argument, NULL, 'e'},
    {NULL, 0, NULL, 0},
};

static struct arguments_status fail_(enum arguments_code code, const char* text)
{
  return (struct arguments_status){.code = code, .text = text};
}

static bool command_(const char* word, enum command* command)
{
  static const struct
  {
    const char* word;
    enum command command;
  } commands[] = {
      {"create", COMMAND_CREATE}, {"start", COMMAND_START},
      {"stop", COMMAND_STOP},     {"kill", COMMAND_KILL},
      {"list", COMMAND_LIST},     {"delete", COMMAND_DELETE},
  };
  for (size_t i = 0; i < sizeof commands / sizeof *commands; ++i) {
    if (!strcmp(word, commands[i].word)) {
      *command = commands[i].command;
      return true;
    }
  }
  return false;
}

static const char** slot_(struct options* options, int id)
{
  switch (id) {
    case 'n':
      return &options->name;
    case 'i':
      return &options->iso;
    case 'c':
      return &options->cpu;
    case 'r':
      return &options->ram;
    case 'd':
      return &options->disk;
  }
  // getopt_long only returns ids from LONG_OPTIONS, the rest are handled
  // before this.
  abort();
}

static bool store_(struct options* options, int id)
{
  if (id == 'e') {
    const bool repeated = options->ephemeral;
    options->ephemeral = true;
    return !repeated;
  }
  const char** slot = slot_(options, id);
  if (*slot)
    return false;
  *slot = optarg;
  return true;
}

// argv[0] is the command word, which getopt skips like a program name.
static struct arguments_status collect_(int argc, char** argv,
                                        struct options* options)
{
  optind = 0;
  opterr = 0;
  int id;
  int index = 0;
  while ((id = getopt_long(argc, argv, "+:", LONG_OPTIONS, &index)) != -1) {
    if (id == ':')
      return fail_(ARGUMENTS_MISSING_VALUE, argv[optind - 1]);
    if (id == '?')
      return fail_(ARGUMENTS_UNKNOWN_OPTION, argv[optind - 1]);
    if (!store_(options, id))
      return fail_(ARGUMENTS_REPEATED_OPTION, LONG_OPTIONS[index].name);
  }
  if (optind < argc)
    return fail_(ARGUMENTS_STRAY_ARGUMENT, argv[optind]);
  return fail_(ARGUMENTS_OK, NULL);
}

static bool name_(const char* name)
{
  const size_t length = strlen(name);
  if (length == 0 || length > NAME_LIMIT)
    return false;
  if (name[0] == '-' || name[0] == '_')
    return false;
  return strspn(name, "abcdefghijklmnopqrstuvwxyz0123456789-_") == length;
}

static bool number_(const char* text, size_t length, uint64_t* number)
{
  if (length == 0 || text[0] < '1' || text[0] > '9')
    return false;
  uint64_t value = 0;
  for (size_t i = 0; i < length; ++i) {
    if (text[i] < '0' || text[i] > '9')
      return false;
    if (__builtin_mul_overflow(value, 10, &value) ||
        __builtin_add_overflow(value, (uint64_t)(text[i] - '0'), &value))
      return false;
  }
  *number = value;
  return true;
}

static bool cpu_(const char* text, unsigned* cpu)
{
  uint64_t count;
  const long cores = sysconf(_SC_NPROCESSORS_ONLN);
  if (!number_(text, strlen(text), &count) || cores < 1 ||
      count > (uint64_t)cores)
    return false;
  *cpu = (unsigned)count;
  return true;
}

static bool size_(const char* text, uint64_t* bytes)
{
  static const char units[] = "MGT";
  const size_t length = strlen(text);
  const char* unit = length > 1 ? strchr(units, text[length - 1]) : NULL;
  if (!unit || !*unit)
    return false;
  uint64_t value;
  const unsigned shift = 20U + 10U * (unsigned)(unit - units);
  if (!number_(text, length - 1, &value) || value > UINT64_MAX >> shift)
    return false;
  *bytes = value << shift;
  return true;
}

// which options each command accepts is decided before any value is read.
static struct arguments_status shape_(const struct options* options,
                                      enum command command)
{
  const bool named = command != COMMAND_LIST;
  const bool full = command == COMMAND_CREATE ||
                    (command == COMMAND_START && options->ephemeral);
  if (options->ephemeral && command != COMMAND_START)
    return fail_(ARGUMENTS_UNEXPECTED_OPTION, "--ephemeral");
  const struct flag flags[] = {{"--name", options->name},
                               {"--iso", options->iso},
                               {"--cpu", options->cpu},
                               {"--ram", options->ram},
                               {"--disk", options->disk}};
  for (size_t i = 0; i < sizeof flags / sizeof *flags; ++i) {
    const bool wanted = i == 0 ? named : full;
    if (wanted && !flags[i].text)
      return fail_(ARGUMENTS_MISSING_OPTION, flags[i].label);
    if (!wanted && flags[i].text)
      return fail_(ARGUMENTS_UNEXPECTED_OPTION, flags[i].label);
  }
  return fail_(ARGUMENTS_OK, NULL);
}

static struct arguments_status values_(const struct options* options,
                                       struct request* request)
{
  request->name = options->name;
  request->iso = options->iso;
  request->ephemeral = options->ephemeral;
  if (options->name && !name_(options->name))
    return fail_(ARGUMENTS_INVALID_NAME, options->name);
  if (options->cpu && !cpu_(options->cpu, &request->cpu))
    return fail_(ARGUMENTS_INVALID_CPU, options->cpu);
  if (options->ram && !size_(options->ram, &request->ram))
    return fail_(ARGUMENTS_INVALID_SIZE, options->ram);
  if (options->disk && !size_(options->disk, &request->disk))
    return fail_(ARGUMENTS_INVALID_SIZE, options->disk);
  return fail_(ARGUMENTS_OK, NULL);
}

struct arguments_status arguments_parse(int argc, char** argv,
                                        struct request* request)
{
  *request = (struct request){0};
  if (argc < 2)
    return fail_(ARGUMENTS_NO_COMMAND, NULL);
  if (!command_(argv[1], &request->command))
    return fail_(ARGUMENTS_UNKNOWN_COMMAND, argv[1]);
  struct options options = {0};
  struct arguments_status status = collect_(argc - 1, argv + 1, &options);
  if (status.code == ARGUMENTS_OK)
    status = shape_(&options, request->command);
  if (status.code == ARGUMENTS_OK)
    status = values_(&options, request);
  return status;
}
