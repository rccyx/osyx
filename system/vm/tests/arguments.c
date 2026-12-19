#include "arguments.h"

#include "check.h"

#include <stdint.h>
#include <stdio.h>
#include <stdlib.h>
#include <string.h>
#include <unistd.h>

static struct arguments_status parse_(char** argv, struct request* request)
{
  int argc = 0;
  while (argv[argc])
    ++argc;
  return arguments_parse(argc, argv, request);
}

static void accepts_complete_create_(void)
{
  char* argv[] = {"vm", "create", "--name", "debian", "--iso", "a.iso", "--cpu",
                  "1",  "--ram",  "8G",     "--disk", "40G",   NULL};
  struct request request;
  check(parse_(argv, &request).code == ARGUMENTS_OK);
  check(request.command == COMMAND_CREATE);
  check(!strcmp(request.name, "debian"));
  check(request.cpu == 1);
  check(request.ram == UINT64_C(8) << 30);
  check(request.disk == UINT64_C(40) << 30);
}

static void rejects_create_without_disk_(void)
{
  char* argv[] = {"vm",    "create", "--name", "debian", "--iso", "a.iso",
                  "--cpu", "1",      "--ram",  "8G",     NULL};
  struct request request;
  const struct arguments_status status = parse_(argv, &request);
  check(status.code == ARGUMENTS_MISSING_OPTION);
  check(!strcmp(status.text, "--disk"));
}

static void accepts_ephemeral_start_with_resources_(void)
{
  char* argv[] = {"vm",     "start", "--name",      "live",  "--iso",
                  "l.iso",  "--cpu", "1",           "--ram", "512M",
                  "--disk", "1T",    "--ephemeral", NULL};
  struct request request;
  check(parse_(argv, &request).code == ARGUMENTS_OK);
  check(request.ephemeral);
  check(request.disk == UINT64_C(1) << 40);
}

static void rejects_resources_on_plain_start_(void)
{
  char* argv[] = {"vm", "start", "--name", "debian", "--cpu", "1", NULL};
  struct request request;
  const struct arguments_status status = parse_(argv, &request);
  check(status.code == ARGUMENTS_UNEXPECTED_OPTION);
  check(!strcmp(status.text, "--cpu"));
}

static void rejects_ephemeral_outside_start_(void)
{
  char* argv[] = {"vm",     "create", "--name",      "debian", "--iso",
                  "a.iso",  "--cpu",  "1",           "--ram",  "8G",
                  "--disk", "40G",    "--ephemeral", NULL};
  struct request request;
  const struct arguments_status status = parse_(argv, &request);
  check(status.code == ARGUMENTS_UNEXPECTED_OPTION);
  check(!strcmp(status.text, "--ephemeral"));
}

static void rejects_names_that_escape_the_state_directory_(void)
{
  const char* names[] = {"../debian", "a/b", ".hidden", "-x", "", "Debian"};
  for (size_t i = 0; i < sizeof names / sizeof *names; ++i) {
    char* argv[] = {"vm", "stop", "--name", (char*)names[i], NULL};
    struct request request;
    check(parse_(argv, &request).code == ARGUMENTS_INVALID_NAME);
  }
}

static void rejects_names_over_64_characters_(void)
{
  char name[66] = {0};
  for (size_t i = 0; i < 65; ++i)
    name[i] = 'a';
  char* argv[] = {"vm", "stop", "--name", name, NULL};
  struct request request;
  check(parse_(argv, &request).code == ARGUMENTS_INVALID_NAME);
}

static void rejects_cpu_counts_outside_the_host_(void)
{
  char* above = NULL;
  check(asprintf(&above, "%ld", sysconf(_SC_NPROCESSORS_ONLN) + 1) >= 0);
  const char* counts[] = {"0", "-1", "1.5", above};
  for (size_t i = 0; i < sizeof counts / sizeof *counts; ++i) {
    char* argv[] = {"vm",    "create", "--name", "debian",
                    "--iso", "a.iso",  "--cpu",  (char*)counts[i],
                    "--ram", "8G",     "--disk", "40G",
                    NULL};
    struct request request;
    check(parse_(argv, &request).code == ARGUMENTS_INVALID_CPU);
  }
  free(above);
}

static void rejects_malformed_and_overflowing_sizes_(void)
{
  const char* sizes[] = {"8",   "8g",        "G",
                         "08G", "8GB",       "0G",
                         "-8G", "16777216T", "99999999999999999999M"};
  for (size_t i = 0; i < sizeof sizes / sizeof *sizes; ++i) {
    char* argv[] = {"vm",     "create",        "--name", "debian", "--iso",
                    "a.iso",  "--cpu",         "1",      "--ram",  "8G",
                    "--disk", (char*)sizes[i], NULL};
    struct request request;
    check(parse_(argv, &request).code == ARGUMENTS_INVALID_SIZE);
  }
}

static void rejects_repeated_options_(void)
{
  char* argv[] = {"vm", "stop", "--name", "a", "--name", "b", NULL};
  struct request request;
  check(parse_(argv, &request).code == ARGUMENTS_REPEATED_OPTION);
}

static void rejects_positional_machine_names_(void)
{
  char* argv[] = {"vm", "stop", "debian", NULL};
  struct request request;
  check(parse_(argv, &request).code == ARGUMENTS_STRAY_ARGUMENT);
}

static void rejects_options_on_list_(void)
{
  char* argv[] = {"vm", "list", "--name", "debian", NULL};
  struct request request;
  check(parse_(argv, &request).code == ARGUMENTS_UNEXPECTED_OPTION);
}

static void rejects_unknown_commands_(void)
{
  char* argv[] = {"vm", "clone", "--name", "debian", NULL};
  struct request request;
  const struct arguments_status status = parse_(argv, &request);
  check(status.code == ARGUMENTS_UNKNOWN_COMMAND);
  check(!strcmp(status.text, "clone"));
}

static void accepts_kill_with_only_a_name_(void)
{
  char* argv[] = {"vm", "kill", "--name", "trix", NULL};
  struct request request;
  check(parse_(argv, &request).code == ARGUMENTS_OK);
  check(request.command == COMMAND_KILL);
  check(!strcmp(request.name, "trix"));
  char* sized[] = {"vm", "kill", "--name", "trix", "--cpu", "2", NULL};
  const struct arguments_status status = parse_(sized, &request);
  check(status.code == ARGUMENTS_UNEXPECTED_OPTION);
  check(!strcmp(status.text, "--cpu"));
}

int main(void)
{
  accepts_complete_create_();
  rejects_create_without_disk_();
  accepts_ephemeral_start_with_resources_();
  rejects_resources_on_plain_start_();
  rejects_ephemeral_outside_start_();
  rejects_names_that_escape_the_state_directory_();
  rejects_names_over_64_characters_();
  rejects_cpu_counts_outside_the_host_();
  rejects_malformed_and_overflowing_sizes_();
  rejects_repeated_options_();
  rejects_positional_machine_names_();
  rejects_options_on_list_();
  rejects_unknown_commands_();
  accepts_kill_with_only_a_name_();
}
