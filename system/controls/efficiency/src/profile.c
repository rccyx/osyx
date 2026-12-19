#include "profile.h"

#include "command.h"

#include <errno.h>
#include <fcntl.h>
#include <stdbool.h>
#include <stdio.h>
#include <stdlib.h>
#include <string.h>
#include <sys/file.h>
#include <sys/stat.h>
#include <unistd.h>

#define PROFILES "org.freedesktop.UPower.PowerProfiles"
#define PROFILE_PATH "/org/freedesktop/UPower/PowerProfiles"
#define SAVER "power-saver"

struct request
{
  enum action action;
  struct mode_error* error;
  bool automatic;
  int file;
};

static __attribute__((warn_unused_result)) int remember_(int file,
                                                         const char* profile)
{
  if (strcmp(profile, "balanced") && strcmp(profile, "performance"))
    return -EOPNOTSUPP;
  if (ftruncate(file, 0) < 0)
    return -errno;
  const size_t length = strlen(profile);
  const ssize_t saved = pwrite(file, profile, length, 0);
  if (saved < 0)
    return -errno;
  return (size_t)saved == length ? 0 : -EIO;
}

static __attribute__((warn_unused_result)) int
restore_(sd_bus* bus, const struct request* request)
{
  struct mode_error* error = request->error;
  error->operation = "read $XDG_RUNTIME_DIR/osyx-efficiency";
  char previous[sizeof("performance")] = {0};
  const ssize_t size = pread(request->file, previous, sizeof(previous), 0);
  if (size < 0)
    return -errno;
  if (!size && request->automatic)
    return 0;

  // only an explicit off may reset an externally selected power saver.
  const char* target = "balanced";
  if (size == sizeof("performance") - 1 &&
      !memcmp(previous, "performance", sizeof("performance") - 1))
    target = "performance";
  else if (size && (size != sizeof("balanced") - 1 ||
                    memcmp(previous, "balanced", sizeof("balanced") - 1)))
    return -EBADMSG;

  error->operation = "restore the previous power profile";
  return sd_bus_set_property(bus, PROFILES, PROFILE_PATH, PROFILES,
                             "ActiveProfile", &error->bus, "s", target);
}

static __attribute__((warn_unused_result)) int
change_(sd_bus* bus, const struct request* request)
{
  struct mode_error* error = request->error;
  error->operation = "read the active power profile";
  char* profile = NULL;
  int rc = sd_bus_get_property_string(bus, PROFILES, PROFILE_PATH, PROFILES,
                                      "ActiveProfile", &error->bus, &profile);
  if (rc < 0)
    return rc;
  const bool active = !strcmp(profile, SAVER);
  const bool enable =
      request->action == TOGGLE ? !active : request->action == ENABLE;
  if (enable && !active) {
    error->operation =
        "save the previous profile in $XDG_RUNTIME_DIR/osyx-efficiency";
    rc = remember_(request->file, profile);
    if (rc >= 0) {
      // a HoldProfile lease would disappear when this command exits.
      error->operation = "activate power-saver";
      rc = sd_bus_set_property(bus, PROFILES, PROFILE_PATH, PROFILES,
                               "ActiveProfile", &error->bus, "s", SAVER);
      // a lost reply doesn't tell us whether the daemon switched profiles.
      if (rc == -ETIMEDOUT || rc == -ECONNRESET || rc == -ENOTCONN ||
          sd_bus_error_has_name(&error->bus, SD_BUS_ERROR_NO_REPLY))
      {
        error->operation = "power-saver activation unconfirmed";
        free(profile);
        return rc;
      }
    }
    if (rc < 0 && ftruncate(request->file, 0) < 0)
      error->cleanup = errno;
  }
  else if (!enable) {
    if (active)
      rc = restore_(bus, request);
    if (rc >= 0 && ftruncate(request->file, 0) < 0) {
      rc = -errno;
      error->operation =
          "clear $XDG_RUNTIME_DIR/osyx-efficiency after switching";
    }
  }
  free(profile);
  return rc;
}

static __attribute__((warn_unused_result)) int apply_(sd_bus* bus,
                                                      struct request request)
{
  struct mode_error* error = request.error;
  error->operation = "locate XDG_RUNTIME_DIR";
  const char* runtime = getenv("XDG_RUNTIME_DIR");
  if (!runtime || runtime[0] != '/')
    return -ENXIO;
  error->operation = "open $XDG_RUNTIME_DIR/osyx-efficiency";
  char* path = NULL;
  if (asprintf(&path, "%s/osyx-efficiency", runtime) < 0)
    return -errno;
  int flags = O_RDWR | O_CLOEXEC | O_NOFOLLOW | O_NONBLOCK;
  if (!request.automatic)
    flags |= O_CREAT;
  const int file = open(path, flags, 0600);
  if (file < 0) {
    const int cause = errno;
    free(path);
    return request.automatic && cause == ENOENT ? 0 : -cause;
  }
  free(path);

  // the charge event and a manual toggle share the same locked inode.
  int rc = 0;
  struct stat info;
  error->operation = "lock $XDG_RUNTIME_DIR/osyx-efficiency";
  if (flock(file, LOCK_EX) < 0 || fstat(file, &info) < 0)
    rc = -errno;
  else if (!S_ISREG(info.st_mode) || info.st_uid != getuid() ||
           info.st_nlink != 1)
    rc = -EPERM;
  else if (!request.automatic || info.st_size) {
    request.file = file;
    rc = change_(bus, &request);
  }
  if (close(file) < 0) {
    const int cause = errno;
    if (rc < 0)
      error->cleanup = cause;
    else {
      error->operation = "close $XDG_RUNTIME_DIR/osyx-efficiency";
      rc = -cause;
    }
  }
  return rc;
}

int efficiency_restore(sd_bus* bus, struct mode_error* error)
{
  return apply_(
      bus,
      (struct request){.action = DISABLE, .automatic = true, .error = error});
}

int efficiency_apply(sd_bus* bus, struct command* command)
{
  if (command->action != STATUS)
    return apply_(bus, (struct request){.action = command->action,
                                        .error = &command->error});

  command->error.operation = "read the active power profile";
  char* profile = NULL;
  const int rc = sd_bus_get_property_string(bus, PROFILES, PROFILE_PATH,
                                            PROFILES, "ActiveProfile",
                                            &command->error.bus, &profile);
  if (rc < 0)
    return rc;
  command->active = !strcmp(profile, SAVER);
  free(profile);
  return 0;
}
