#include "arguments.h"
#include "machine/machine.h"
#include "storage/storage.h"

#include <libvirt/libvirt.h>
#include <stdbool.h>
#include <stdio.h>
#include <stdlib.h>
#include <string.h>
#include <unistd.h>

enum
{
  USAGE_ERROR = 2
};

static const char USAGE[] =
    "usage:\n"
    "  vm create --name NAME --iso PATH --cpu N --ram SIZE --disk SIZE\n"
    "  vm start --name NAME\n"
    "  vm start --name NAME --iso PATH --cpu N --ram SIZE --disk SIZE "
    "--ephemeral\n"
    "  vm stop --name NAME\n"
    "  vm kill --name NAME\n"
    "  vm list\n"
    "  vm delete --name NAME\n"
    "SIZE is a whole number of M, G or T, like 8G.\n";

static const char* arguments_reason_(enum arguments_code code)
{
  switch (code) {
    case ARGUMENTS_OK:
      return "ok";
    case ARGUMENTS_NO_COMMAND:
      return "missing command";
    case ARGUMENTS_UNKNOWN_COMMAND:
      return "unknown command";
    case ARGUMENTS_UNKNOWN_OPTION:
      return "unknown option";
    case ARGUMENTS_MISSING_VALUE:
      return "missing value for";
    case ARGUMENTS_REPEATED_OPTION:
      return "repeated option";
    case ARGUMENTS_STRAY_ARGUMENT:
      return "unexpected argument";
    case ARGUMENTS_MISSING_OPTION:
      return "missing option";
    case ARGUMENTS_UNEXPECTED_OPTION:
      return "this command doesn't take";
    case ARGUMENTS_INVALID_NAME:
      return "names are 1 to 64 of a-z, 0-9, - and _, got";
    case ARGUMENTS_INVALID_CPU:
      return "CPU count must be 1 up to the host's core count, got";
    case ARGUMENTS_INVALID_SIZE:
      return "sizes are a whole number of M, G or T, got";
  }
  abort();
}

static void storage_(const struct storage_status* status)
{
  const char* path = status->path.text;
  switch (status->code) {
    case STORAGE_OK:
      return;
    case STORAGE_NO_HOME:
      dprintf(STDERR_FILENO, "HOME isn't an absolute path\n");
      return;
    case STORAGE_TOO_LONG:
      dprintf(STDERR_FILENO, "path too long: %s\n", path);
      return;
    case STORAGE_FAILED:
      dprintf(STDERR_FILENO, "can't %s %s: %s\n", status->step, path,
              strerror(status->errnum));
      return;
    case STORAGE_NOT_FILE:
      dprintf(STDERR_FILENO, "%s isn't a regular file\n", path);
      return;
    case STORAGE_CONFLICT:
      dprintf(STDERR_FILENO, "a different ISO is already imported as %s\n",
              path);
      return;
    case STORAGE_LEFTOVER:
      dprintf(STDERR_FILENO, "%s already exists, remove it first\n", path);
      return;
  }
}

static const char* libvirt_(const virError* error)
{
  return error->message ? error->message : "unknown libvirt error";
}

// each case reads only the cause member its code names.
static void machine_(const struct machine_status* status)
{
  switch (status->code) {
    case MACHINE_OK:
      return;
    case MACHINE_EXISTS:
      dprintf(STDERR_FILENO, "a machine with this name already exists\n");
      return;
    case MACHINE_MISSING:
      dprintf(STDERR_FILENO, "no such machine\n");
      return;
    case MACHINE_FOREIGN:
      dprintf(STDERR_FILENO, "not created by vm, leaving it alone\n");
      return;
    case MACHINE_RUNNING:
      dprintf(STDERR_FILENO, "it's running\n");
      return;
    case MACHINE_STOPPED:
      dprintf(STDERR_FILENO, "it isn't running\n");
      return;
    case MACHINE_NO_KVM:
      dprintf(STDERR_FILENO, "KVM is unavailable: %s\n",
              strerror(status->cause.errnum));
      return;
    case MACHINE_NO_WAYLAND:
      dprintf(STDERR_FILENO, "no Wayland session to open the window in\n");
      return;
    case MACHINE_STORAGE:
      storage_(&status->cause.storage);
      return;
    case MACHINE_FILES_KEPT:
      dprintf(STDERR_FILENO, "the machine is gone but its files stayed: ");
      storage_(&status->cause.storage);
      return;
    case MACHINE_DISK:
      dprintf(STDERR_FILENO, "can't create the virtual disk: %s\n",
              libvirt_(&status->cause.libvirt));
      return;
    case MACHINE_LIBVIRT:
      dprintf(STDERR_FILENO, "%s\n", libvirt_(&status->cause.libvirt));
      return;
    case MACHINE_LOST:
      dprintf(STDERR_FILENO, "lost the libvirt connection, its files stay "
                             "until the next ephemeral run\n");
      return;
    case MACHINE_SIGNALS:
      dprintf(STDERR_FILENO, "can't watch for interrupts: %s\n",
              strerror(status->cause.errnum));
      return;
    case MACHINE_DESCRIBE:
      dprintf(STDERR_FILENO, "can't describe the machine: %s\n",
              strerror(status->cause.errnum));
      return;
    case MACHINE_OUTPUT:
      dprintf(STDERR_FILENO, "can't write the output: %s\n",
              strerror(status->cause.errnum));
      return;
  }
}

static void report_(const struct request* request,
                    const struct machine_status* status)
{
  static const char* const verbs[] = {
      [COMMAND_CREATE] = "create", [COMMAND_START] = "start",
      [COMMAND_STOP] = "stop",     [COMMAND_KILL] = "kill",
      [COMMAND_LIST] = "list",     [COMMAND_DELETE] = "delete",
  };
  const char* verb = verbs[request->command];
  if (status->code != MACHINE_OK && request->name)
    dprintf(STDERR_FILENO, "vm: %s '%s': ", verb, request->name);
  else if (status->code != MACHINE_OK)
    dprintf(STDERR_FILENO, "vm: %s: ", verb);
  machine_(status);
  if (status->cleanup.code != STORAGE_OK) {
    dprintf(STDERR_FILENO, "vm: %s: cleanup: ", verb);
    storage_(&status->cleanup);
  }
}

static struct machine_status run_(virConnectPtr connection,
                                  const struct request* request)
{
  switch (request->command) {
    case COMMAND_CREATE:
      return machine_create(connection, request);
    case COMMAND_START:
      return machine_start(connection, request);
    case COMMAND_STOP:
    {
      const struct machine_status status =
          machine_stop(connection, request->name);
      if (status.code == MACHINE_OK)
        printf("shutdown requested, the guest decides when it's done\n");
      return status;
    }
    case COMMAND_KILL:
      return machine_kill(connection, request->name);
    case COMMAND_LIST:
      return machine_list(connection);
    case COMMAND_DELETE:
      return machine_delete(connection, request->name);
  }
  abort();
}

int main(int argc, char** argv)
{
  struct request request;
  const struct arguments_status parsed = arguments_parse(argc, argv, &request);
  if (parsed.code != ARGUMENTS_OK) {
    const char* reason = arguments_reason_(parsed.code);
    if (parsed.text)
      dprintf(STDERR_FILENO, "vm: %s %s\n", reason, parsed.text);
    else
      dprintf(STDERR_FILENO, "vm: %s\n", reason);
    dprintf(STDERR_FILENO, "%s", USAGE);
    return USAGE_ERROR;
  }
  virConnectPtr connection = NULL;
  struct machine_status status = machine_connect(&connection);
  if (status.code == MACHINE_OK)
    status = run_(connection, &request);
  report_(&request, &status);
  const bool succeeded = status.code == MACHINE_OK;
  machine_release(&status);
  if (connection)
    virConnectClose(connection);
  return succeeded ? EXIT_SUCCESS : EXIT_FAILURE;
}
