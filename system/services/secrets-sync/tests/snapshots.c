#include "check.h"
#include "filesystem/filesystem.h"

#include <errno.h>
#include <fcntl.h>
#include <string.h>

static void snapshot_survives_source_changes_(void)
{
  char path[] = "/tmp/secrets-sync-snapshot-XXXXXX";
  check(mkdtemp(path));
  int root = open(path, O_DIRECTORY | O_RDONLY);
  check(root >= 0);
  int file = openat(root, "account.gpg", O_CREAT | O_EXCL | O_RDWR, 0600);
  check(file >= 0);
  check(write(file, "original", 8) == 8);
  int copy = snapshot(root, "account.gpg");
  check(copy >= 0);
  check(pwrite(file, "modified", 8, 0) == 8);
  char contents[8];
  check(read(copy, contents, 8) == 8);
  check(!memcmp(contents, "original", 8));
  close(copy);
  close(file);
  check(unlinkat(root, "account.gpg", 0) == 0);
  close(root);
  check(rmdir(path) == 0);
}

static void refuses_symlink_components_(void)
{
  char path[] = "/tmp/secrets-sync-links-XXXXXX";
  check(mkdtemp(path));
  int root = open(path, O_DIRECTORY | O_RDONLY);
  check(root >= 0);
  check(symlinkat(".", root, "alias") == 0);
  check(symlinkat("missing", root, "link.gpg") == 0);
  check(snapshot(root, "alias/account.gpg") < 0 && errno == ELOOP);
  check(snapshot(root, "link.gpg") < 0 && errno == ELOOP);
  check(snapshot(root, "missing.gpg") < 0 && errno == ENOENT);
  check(unlinkat(root, "alias", 0) == 0);
  check(unlinkat(root, "link.gpg", 0) == 0);
  close(root);
  check(rmdir(path) == 0);
}

int main(void)
{
  snapshot_survives_source_changes_();
  refuses_symlink_components_();
  return 0;
}
