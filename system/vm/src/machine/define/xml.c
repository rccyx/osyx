#include "machine/define/xml.h"

#include "machine/domain.h"

#include <errno.h>
#include <inttypes.h>
#include <limits.h>
#include <stdbool.h>
#include <stdio.h>
#include <stdlib.h>
#include <string.h>

enum
{
  // the longest XML entity, &quot;, is six bytes
  ENTITY_LIMIT = 6,
  FIELDS = 5
};

// q35 with KVM and the host CPU. UEFI firmware with secure boot off, so
// unsigned installers like Arch boot. the disk boots first, so the ISO
// only boots while the disk is still empty. libvirt can't express
// grab-mod or window-close for SDL, so the passthrough -display wins over
// the one libvirt emits. there's no clipboard agent, shared folder or
// host USB device. a literal macro lets the compiler check it against
// asprintf's arguments.
#define TEMPLATE                                                               \
  "<domain type='kvm' "                                                        \
  "xmlns:qemu='http://libvirt.org/schemas/domain/qemu/1.0'>\n"                 \
  "  <name>%s</name>\n"                                                        \
  "  <metadata><osyx:vm xmlns:osyx='" DOMAIN_NAMESPACE "'/></metadata>\n"      \
  "  <memory unit='KiB'>%" PRIu64 "</memory>\n"                                \
  "  <vcpu>%u</vcpu>\n"                                                        \
  "  <os firmware='efi'>\n"                                                    \
  "    <type arch='x86_64' machine='q35'>hvm</type>\n"                         \
  "    <firmware><feature enabled='no' name='secure-boot'/></firmware>\n"      \
  "    <nvram>%s</nvram>\n"                                                    \
  "  </os>\n"                                                                  \
  "  <features><acpi/></features>\n"                                           \
  "  <cpu mode='host-passthrough'/>\n"                                         \
  "  <devices>\n"                                                              \
  "    <disk type='file' device='disk'>\n"                                     \
  "      <driver name='qemu' type='qcow2' discard='unmap'/>\n"                 \
  "      <source file='%s'/>\n"                                                \
  "      <target dev='vda' bus='virtio'/>\n"                                   \
  "      <boot order='1'/>\n"                                                  \
  "    </disk>\n"                                                              \
  "    <disk type='file' device='cdrom'>\n"                                    \
  "      <driver name='qemu' type='raw'/>\n"                                   \
  "      <source file='%s'/>\n"                                                \
  "      <target dev='sda' bus='sata'/>\n"                                     \
  "      <readonly/>\n"                                                        \
  "      <boot order='2'/>\n"                                                  \
  "    </disk>\n"                                                              \
  "    <controller type='usb' model='qemu-xhci'/>\n"                           \
  "    <input type='tablet' bus='usb'/>\n"                                     \
  "%s"                                                                         \
  "    <graphics type='sdl'><gl enable='yes'/></graphics>\n"                   \
  "    <video>\n"                                                              \
  "      <model type='virtio' heads='1'>\n"                                    \
  "        <acceleration accel3d='yes'/>\n"                                    \
  "      </model>\n"                                                           \
  "    </video>\n"                                                             \
  "  </devices>\n"                                                             \
  "  <qemu:commandline>\n"                                                     \
  "    <qemu:arg value='-display'/>\n"                                         \
  "    <qemu:arg value='sdl,gl=on,grab-mod=rctrl,window-close=off'/>\n"        \
  "    <qemu:env name='SDL_VIDEODRIVER' value='wayland'/>\n"                   \
  "    <qemu:env name='SDL_VIDEO_WAYLAND_ALLOW_LIBDECOR' value='0'/>\n"        \
  "    <qemu:env name='WAYLAND_DISPLAY' value='%s'/>\n"                        \
  "    <qemu:env name='XDG_RUNTIME_DIR' value='%s'/>\n"                        \
  "  </qemu:commandline>\n"                                                    \
  "</domain>\n"

static const char NETWORK[] =
    "    <interface type='user'><model type='virtio'/></interface>\n";

// returns the escaped copy for the caller to free, or NULL with errno set.
static char* escape_(const char* text)
{
  const size_t length = strlen(text);
  if (length >= PATH_MAX) {
    errno = ENAMETOOLONG;
    return NULL;
  }
  char* escaped = malloc(length * ENTITY_LIMIT + 1);
  if (!escaped)
    return NULL;
  char* out = escaped;
  for (; *text; ++text) {
    const char* entity = NULL;
    switch (*text) {
      case '&':
        entity = "&amp;";
        break;
      case '<':
        entity = "&lt;";
        break;
      case '>':
        entity = "&gt;";
        break;
      case '\'':
        entity = "&apos;";
        break;
      case '"':
        entity = "&quot;";
        break;
      default:
        *out++ = *text;
        continue;
    }
    out = stpcpy(out, entity);
  }
  *out = '\0';
  return escaped;
}

static char* render_(const struct guest* guest, char** fields)
{
  char* xml = NULL;
  const int length =
      asprintf(&xml, TEMPLATE, guest->name, guest->ram / 1024, guest->cpu,
               fields[0], fields[1], fields[2], guest->network ? NETWORK : "",
               fields[3], fields[4]);
  return length < 0 ? NULL : xml;
}

char* xml_domain(const struct guest* guest)
{
  const char* values[FIELDS] = {guest->firmware, guest->disk, guest->iso,
                                guest->display.wayland, guest->display.runtime};
  char* fields[FIELDS] = {0};
  bool escaped = true;
  for (size_t i = 0; i < FIELDS && escaped; ++i) {
    fields[i] = escape_(values[i]);
    escaped = fields[i] != NULL;
  }
  char* xml = escaped ? render_(guest, fields) : NULL;
  // free can reset errno, the caller reads it on NULL.
  const int errnum = errno;
  for (size_t i = 0; i < FIELDS; ++i)
    free(fields[i]);
  errno = errnum;
  return xml;
}

char* xml_pool(const char* name, const char* directory)
{
  char* path = escape_(directory);
  if (!path)
    return NULL;
  char* xml = NULL;
  const int length = asprintf(&xml,
                              "<pool type='dir'><name>%s</name>"
                              "<target><path>%s</path></target></pool>",
                              name, path);
  const int errnum = errno;
  free(path);
  errno = errnum;
  return length < 0 ? NULL : xml;
}

char* xml_volume(uint64_t bytes)
{
  char* xml = NULL;
  const int length =
      asprintf(&xml,
               "<volume><name>disk.qcow2</name>"
               "<capacity unit='bytes'>%" PRIu64 "</capacity>"
               "<target><format type='qcow2'/></target></volume>",
               bytes);
  return length < 0 ? NULL : xml;
}
