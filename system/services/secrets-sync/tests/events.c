#include "check.h"
#include "watch.h"

#include <fcntl.h>
#include <string.h>
#include <sys/stat.h>

static void queues_closed_files_and_rescans_new_directories_(void)
{
  char path[] = "/tmp/secrets-sync-events-XXXXXX";
  check(mkdtemp(path));
  check(chdir(path) == 0);
  const int root = open(".", O_DIRECTORY | O_RDONLY | O_CLOEXEC);
  check(root >= 0);
  check(mkdir("vpn", 0700) == 0);
  check(mkdir(".git", 0700) == 0);
  struct watcher watcher;
  check(watcher_open(&watcher, root));

  struct changes changes = {0};
  const int file = open("vpn/account.gpg", O_CREAT | O_WRONLY, 0600);
  check(file >= 0);
  check(write(file, "sample", 6) == 6);
  check(watcher_read(&watcher, &changes));
  check(!changes.full && !changes.paths.count);
  check(close(file) == 0);
  check(watcher_read(&watcher, &changes));
  check(!changes.full && changes.paths.count == 1);
  check(!strcmp(changes.paths.items[0], "vpn/account.gpg"));
  free_paths(&changes.paths);

  check(mkdir(".git/objects", 0700) == 0);
  check(watcher_read(&watcher, &changes));
  check(!changes.full && !changes.paths.count);
  check(mkdir("vault", 0700) == 0);
  check(watcher_read(&watcher, &changes));
  check(changes.full);
  watcher_close(&watcher);

  check(close(root) == 0);
  check(unlink("vpn/account.gpg") == 0);
  check(rmdir("vpn") == 0);
  check(rmdir(".git/objects") == 0);
  check(rmdir(".git") == 0);
  check(rmdir("vault") == 0);
  check(chdir("/") == 0);
  check(rmdir(path) == 0);
}

int main(void)
{
  queues_closed_files_and_rescans_new_directories_();
}
