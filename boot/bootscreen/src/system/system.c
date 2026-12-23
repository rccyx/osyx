#include "system.h"

#include "../assets/assets.h"
#include "../command.h"
#include "../fs.h"

#include <ctype.h>
#include <errno.h>
#include <fcntl.h>
#include <stdio.h>
#include <stdlib.h>
#include <string.h>
#include <sys/file.h>
#include <sys/socket.h>
#include <sys/stat.h>
#include <unistd.h>

#define STATE "/var/lib/bootscreen"
#define ROLLBACK STATE "/rollback"
#define MENU "/boot/efi/EFI/bootscreen"
#define SIGNED "/usr/local/sbin/osyx-boot"
#define SPLASH "/usr/share/plymouth/themes/bootscreen"

struct placement
{
  const struct bundle* bundle;
  const char* root;
};

static void chomp_(char* text)
{
  size_t length = strlen(text);
  while (length > 0 && isspace((unsigned char)text[length - 1])) {
    text[--length] = '\0';
  }
}

static struct status capture_(const char* const* argv, struct output* output)
{
  const struct status captured = command_capture(argv, output);
  if (captured.code == STATUS_OK) {
    chomp_(output->text);
  }
  return captured;
}

static struct status destination_(const struct image* image, struct path* path)
{
  if (strncmp(image->name, "refind/", 7) == 0) {
    return fs_join((struct join){MENU, image->name + 7}, path);
  }
  return fs_join((struct join){SPLASH, image->name + strlen("plymouth/")},
                 path);
}

// /boot/efi must still be the ESP bootscreen was installed on
static struct status mounted_(void)
{
  struct text expected;
  struct output fs;
  struct output device;
  struct output uuid;
  const char* const type[] = {"/usr/bin/findmnt", "-n",        "-o", "FSTYPE",
                              "--mountpoint",     "/boot/efi", NULL};
  const char* const source[] = {"/usr/bin/findmnt", "-n",        "-o", "SOURCE",
                                "--mountpoint",     "/boot/efi", NULL};
  struct status status = fs_read(STATE "/esp-uuid", &expected);
  if (status.code == STATUS_OK) {
    chomp_(expected.bytes);
    status = capture_(type, &fs);
  }
  if (status.code == STATUS_OK) {
    status = capture_(source, &device);
  }
  if (status.code != STATUS_OK) {
    return status;
  }
  const char* const partition[] = {"/usr/bin/lsblk", "-ndo", "PARTUUID",
                                   device.text, NULL};
  status = capture_(partition, &uuid);
  if (status.code != STATUS_OK) {
    return status;
  }
  if (strcmp(fs.text, "vfat") != 0 || expected.bytes[0] == '\0' ||
      strcmp(uuid.text, expected.bytes) != 0)
  {
    return status_errno("unexpected EFI partition", ENODEV);
  }
  return status_ok();
}

// writes every image under root, or to its live location when root is NULL
static struct status place_(struct placement placement)
{
  const struct bundle* bundle = placement.bundle;
  for (size_t index = 0; index < ASSETS_COUNT; ++index) {
    const struct image* image = &bundle->images[index];
    struct path path;
    struct status status =
        placement.root
            ? fs_join((struct join){placement.root, image->name}, &path)
            : destination_(image, &path);
    if (status.code == STATUS_OK) {
      status = assets_store(path.text, assets_bytes(bundle, index));
    }
    if (status.code != STATUS_OK) {
      return status;
    }
  }
  sync();
  return status_ok();
}

static struct status publish_(const struct bundle* bundle)
{
  return place_((struct placement){bundle, NULL});
}

static struct status installed_(struct bundle* previous)
{
  for (size_t index = 0; index < ASSETS_COUNT; ++index) {
    struct path path;
    struct status status = destination_(&previous->images[index], &path);
    if (status.code == STATUS_OK) {
      status = assets_read(previous, (struct source){index, path.text});
    }
    if (status.code != STATUS_OK) {
      return status;
    }
  }
  return status_ok();
}

// a copy on disk outlives a crash between publishing and rebuilding
static struct status backup_(const struct bundle* previous)
{
  if (mkdir(ROLLBACK, 0700) != 0) {
    return status_errno(ROLLBACK, errno);
  }
  struct status status = fs_create(ROLLBACK "/refind/icons");
  if (status.code == STATUS_OK) {
    status = fs_create(ROLLBACK "/plymouth");
  }
  if (status.code == STATUS_OK) {
    status = place_((struct placement){previous, ROLLBACK});
  }
  if (status.code != STATUS_OK) {
    // a leftover rollback directory blocks the next apply with EEXIST, which
    // names it, so the backup failure stays the one reported
    const struct status removed = fs_remove(ROLLBACK);
    (void)removed;
  }
  return status;
}

static struct status rebuild_(void)
{
  // where the installer signed the boot files, the splash lives inside one
  if (access(SIGNED, X_OK) == 0) {
    const char* const sign[] = {SIGNED, NULL};
    return command_run(sign);
  }
  const char* const argv[] = {"/usr/sbin/update-initramfs", "-u", "-k", "all",
                              NULL};
  return command_run(argv);
}

static struct status deploy_(const struct bundle* bundle)
{
  const struct status published = publish_(bundle);
  return published.code == STATUS_OK ? rebuild_() : published;
}

static struct status restore_(const struct bundle* previous,
                              struct status failure)
{
  fprintf(stderr, "bootscreen: update failed, restoring previous theme\n");
  struct status restored = deploy_(previous);
  if (restored.code == STATUS_OK) {
    const struct status cleared = fs_remove(ROLLBACK);
    return cleared.code == STATUS_OK ? failure : cleared;
  }
  char subject[sizeof restored.subject];
  snprintf(subject, sizeof subject,
           "rollback failed, backups kept in " ROLLBACK ": %.400s",
           restored.subject);
  memcpy(restored.subject, subject, sizeof subject);
  return restored;
}

static struct status update_(const struct bundle* bundle,
                             struct bundle* previous)
{
  struct status status = installed_(previous);
  if (status.code == STATUS_OK) {
    status = backup_(previous);
  }
  if (status.code != STATUS_OK) {
    return status;
  }
  if (assets_equal(bundle, previous)) {
    return fs_remove(ROLLBACK);
  }
  status = deploy_(bundle);
  if (status.code != STATUS_OK) {
    return restore_(previous, status);
  }
  return fs_remove(ROLLBACK);
}

static struct status authorized_(void)
{
  struct text record;
  struct ucred peer;
  socklen_t length = sizeof peer;
  if (geteuid() != 0) {
    return status_fail((struct cause){STATUS_DENIED, "bootscreen apply"});
  }
  const struct status loaded = fs_read(STATE "/owner-uid", &record);
  if (loaded.code != STATUS_OK) {
    return loaded;
  }
  char* end = NULL;
  const unsigned long owner = strtoul(record.bytes, &end, 10);
  if (end == record.bytes || owner == 0 ||
      getsockopt(STDIN_FILENO, SOL_SOCKET, SO_PEERCRED, &peer, &length) != 0 ||
      peer.uid != owner)
  {
    return status_fail((struct cause){STATUS_DENIED, "bootscreen socket peer"});
  }
  return status_ok();
}

static struct status apply_(const struct bundle* bundle)
{
  const int lock = open("/run/bootscreen.lock",
                        O_WRONLY | O_CREAT | O_CLOEXEC | O_NOFOLLOW, 0600);
  if (lock < 0 || flock(lock, LOCK_EX) != 0) {
    const struct status failed = status_errno("/run/bootscreen.lock", errno);
    if (lock >= 0) {
      close(lock);
    }
    return failed;
  }
  struct stat info;
  struct status status = status_ok();
  struct bundle previous = {0};
  if (stat(STATE "/installed", &info) != 0 || !S_ISREG(info.st_mode)) {
    status = status_errno("bootscreen isn't installed", ENOENT);
  }
  if (status.code == STATUS_OK) {
    status = mounted_();
  }
  if (status.code == STATUS_OK) {
    status = assets_open(&previous);
  }
  if (status.code == STATUS_OK) {
    status = update_(bundle, &previous);
  }
  assets_close(&previous);
  close(lock);
  return status;
}

struct status system_initial(const char* directory)
{
  if (geteuid() != 0) {
    return status_fail((struct cause){STATUS_DENIED, "bootscreen initial"});
  }
  struct bundle bundle = {0};
  struct status status = mounted_();
  if (status.code == STATUS_OK) {
    status = assets_open(&bundle);
  }
  if (status.code == STATUS_OK) {
    status = assets_load(&bundle, directory);
  }
  if (status.code == STATUS_OK) {
    status = publish_(&bundle);
  }
  assets_close(&bundle);
  return status;
}

struct status system_apply(void)
{
  struct bundle bundle = {0};
  struct status status = authorized_();
  if (status.code == STATUS_OK) {
    status = assets_open(&bundle);
  }
  if (status.code == STATUS_OK) {
    status = assets_receive(STDIN_FILENO, &bundle);
  }
  if (status.code == STATUS_OK) {
    status = apply_(&bundle);
  }
  assets_reply(STDIN_FILENO, status.code == STATUS_OK);
  assets_close(&bundle);
  return status;
}
