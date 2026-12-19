#include "machine/domain.h"
#include "machine/machine.h"

#include <errno.h>
#include <inttypes.h>
#include <stdbool.h>
#include <stdint.h>
#include <stdio.h>
#include <stdlib.h>

#define ROW "%-16s %-9s %-4s %-6s %-6s %s\n"

struct row
{
  char* cpu;
  char* ram;
  char* disk;
};

static const char* state_(virDomainPtr domain)
{
  int state;
  int reason;
  if (virDomainGetState(domain, &state, &reason, 0) < 0)
    return "unknown";
  switch ((virDomainState)state) {
    case VIR_DOMAIN_RUNNING:
    case VIR_DOMAIN_BLOCKED:
      return "running";
    case VIR_DOMAIN_PAUSED:
      return "paused";
    case VIR_DOMAIN_SHUTDOWN:
      return "stopping";
    case VIR_DOMAIN_SHUTOFF:
      return "stopped";
    case VIR_DOMAIN_CRASHED:
      return "crashed";
    case VIR_DOMAIN_PMSUSPENDED:
      return "suspended";
    case VIR_DOMAIN_NOSTATE:
      return "unknown";
  }
  return "unknown";
}

// the largest unit that divides evenly, matching how sizes are typed.
static char* size_(uint64_t bytes)
{
  static const char units[] = "TGM";
  unsigned shift = 20;
  char unit = 'M';
  for (unsigned i = 0; i < sizeof units - 1; ++i) {
    const unsigned candidate = 40U - 10U * i;
    const uint64_t step = UINT64_C(1) << candidate;
    if (bytes >= step && bytes % step == 0) {
      shift = candidate;
      unit = units[i];
      break;
    }
  }
  char* text = NULL;
  if (asprintf(&text, "%" PRIu64 "%c", bytes >> shift, unit) < 0)
    return NULL;
  return text;
}

static void print_(virDomainPtr domain)
{
  struct row row = {0};
  virDomainInfo info;
  if (virDomainGetInfo(domain, &info) == 0) {
    if (asprintf(&row.cpu, "%u", info.nrVirtCpu) < 0)
      row.cpu = NULL;
    row.ram = size_((uint64_t)info.maxMem * 1024);
  }
  virDomainBlockInfo block;
  if (virDomainGetBlockInfo(domain, "vda", &block, 0) == 0)
    row.disk = size_(block.capacity);
  const int persistent = virDomainIsPersistent(domain);
  printf(ROW, virDomainGetName(domain), state_(domain), row.cpu ? row.cpu : "-",
         row.ram ? row.ram : "-", row.disk ? row.disk : "-",
         persistent == 1 ? "persistent" : "ephemeral");
  free(row.cpu);
  free(row.ram);
  free(row.disk);
}

struct machine_status machine_list(virConnectPtr connection)
{
  virDomainPtr* domains = NULL;
  const int count = virConnectListAllDomains(connection, &domains, 0);
  if (count < 0)
    return domain_failure(MACHINE_LIBVIRT);
  printf(ROW, "NAME", "STATE", "CPU", "RAM", "DISK", "MODE");
  struct machine_status status = domain_outcome(MACHINE_OK);
  for (int i = 0; i < count; ++i) {
    bool owned = false;
    if (status.code == MACHINE_OK)
      status = domain_owned(domains[i], &owned);
    if (status.code == MACHINE_OK && owned)
      print_(domains[i]);
    virDomainFree(domains[i]);
  }
  free(domains);
  if (status.code != MACHINE_OK)
    return status;
  if (fflush(stdout) || ferror(stdout))
    return (struct machine_status){.code = MACHINE_OUTPUT,
                                   .cause.errnum = errno ? errno : EIO};
  return domain_outcome(MACHINE_OK);
}
