#ifndef VM_MACHINE_DEFINE_XML_H
#define VM_MACHINE_DEFINE_XML_H

#include <stdbool.h>
#include <stdint.h>

// the Wayland session QEMU draws its SDL window into.
struct display
{
  const char* wayland;
  const char* runtime;
};

// everything the domain XML describes.
struct guest
{
  const char* name;
  const char* iso;
  const char* disk;
  const char* firmware;
  struct display display;
  unsigned cpu;
  uint64_t ram;
  bool network;
};

// these return text owned by the caller, released with free, or NULL with
// errno set.
__attribute__((warn_unused_result)) char* xml_domain(const struct guest* guest);
__attribute__((warn_unused_result)) char* xml_pool(const char* name,
                                                   const char* directory);
__attribute__((warn_unused_result)) char* xml_volume(uint64_t bytes);

#endif
