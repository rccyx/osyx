#include "check.h"
#include "disks.h"

#include <string.h>

static void write_table_(const char* path, const char* mounts)
{
  FILE* table = fopen(path, "we");
  check(table);
  check(fputs(mounts, table) >= 0);
  check(fclose(table) == 0);
}

static void watches_each_writable_local_filesystem_once_(void)
{
  char path[] = "/tmp/disk-test-XXXXXX";
  const int fd = mkstemp(path);
  check(fd >= 0 && close(fd) == 0);
  write_table_(path, "/dev/sda2 / ext4 rw,relatime,errors=remount-ro 0 0\n"
                     "/dev/sda2 /var ext4 rw 0 0\n"
                     "/dev/sda3 /usr ext4 ro,relatime 0 0\n"
                     "/dev/sdb1 /media/ash/stick vfat rw 0 0\n"
                     "/dev/sdc1 /run/media/ash/stick vfat rw 0 0\n"
                     "/dev/fuse /proc fuse rw 0 0\n"
                     "nas:/backup /srv nfs4 rw 0 0\n"
                     "tmpfs /run tmpfs rw 0 0\n"
                     "tmpfs /tmp tmpfs rw 0 0\n");
  struct disks disks = {0};
  check(scan_disks(&disks, path).code == SCAN_OK);
  check(disks.count == 2);
  check(!strcmp(disks.items[0].path, "/"));
  check(!strcmp(disks.items[1].path, "/tmp"));
  check(disks.items[0].present && !disks.items[0].errnum);
  check(disks.items[0].space.total >= disks.items[0].space.available);
  check(disks.items[0].space.total > 0);
  free_disks(&disks);
  check(unlink(path) == 0);
}

static void unmounted_disk_forgets_its_dismissal_(void)
{
  char path[] = "/tmp/disk-test-XXXXXX";
  const int fd = mkstemp(path);
  check(fd >= 0 && close(fd) == 0);
  write_table_(path, "/dev/sda2 / ext4 rw 0 0\n/dev/sda3 /usr ext4 rw 0 0\n");
  struct disks disks = {0};
  check(scan_disks(&disks, path).code == SCAN_OK);
  disk_dismiss(&disks.items[0].state, LOW);
  disk_dismiss(&disks.items[1].state, FULL);

  write_table_(path, "/dev/sda2 / ext4 rw 0 0\n");
  check(scan_disks(&disks, path).code == SCAN_OK);
  check(disks.count == 2 && !disks.items[1].present);
  check(disks.items[0].state.dismissed == LOW);
  check(disks.items[1].state.dismissed == CLEAR);
  free_disks(&disks);
  check(unlink(path) == 0);
}

static void failed_measurement_keeps_the_last_reading_(void)
{
  char path[] = "/tmp/disk-test-XXXXXX";
  const int fd = mkstemp(path);
  check(fd >= 0 && close(fd) == 0);
  write_table_(path, "/dev/sda2 / ext4 rw 0 0\n");
  struct disks disks = {0};
  check(scan_disks(&disks, path).code == SCAN_OK);
  const uint64_t total = disks.items[0].space.total;
  write_table_(path, "/dev/sda2 /missing\\040disk ext4 rw 0 0\n");
  check(scan_disks(&disks, path).code == SCAN_OK);
  check(disks.items[0].errnum != 0);
  check(!strcmp(disks.items[0].path, "/missing disk"));
  check(disks.items[0].space.total == total);
  free_disks(&disks);
  check(unlink(path) == 0);
}

static void missing_mount_table_is_an_error_(void)
{
  struct disks disks = {0};
  const struct scan_status status = scan_disks(&disks, "/missing/mounts");
  check(status.code == SCAN_OPEN_FAILED && status.errnum != 0);
}

int main(void)
{
  watches_each_writable_local_filesystem_once_();
  unmounted_disk_forgets_its_dismissal_();
  failed_measurement_keeps_the_last_reading_();
  missing_mount_table_is_an_error_();
}
