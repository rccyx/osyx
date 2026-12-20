#include "assets/assets.h"
#include "command.h"
#include "fs.h"
#include "status.h"
#include "system/system.h"
#include "theme.h"

#include <errno.h>
#include <fcntl.h>
#include <stdio.h>
#include <stdlib.h>
#include <string.h>
#include <sys/file.h>
#include <sysexits.h>
#include <unistd.h>

struct invocation
{
  int argc;
  char** argv;
};

static struct status cache_(struct path* cache)
{
  const char* home = getenv("HOME");
  if (home == NULL || home[0] != '/') {
    return status_errno("HOME", EINVAL);
  }
  const char* xdg = getenv("XDG_CACHE_HOME");
  const struct status joined =
      xdg != NULL && xdg[0] == '/'
          ? fs_join((struct join){xdg, "osyx/bootscreen"}, cache)
          : fs_join((struct join){home, ".cache/osyx/bootscreen"}, cache);
  return joined.code == STATUS_OK ? fs_create(cache->text) : joined;
}

static struct status temporary_(const struct path* cache,
                                struct path* directory)
{
  const struct status joined =
      fs_join((struct join){cache->text, "theme-XXXXXX"}, directory);
  if (joined.code != STATUS_OK) {
    return joined;
  }
  if (mkdtemp(directory->text) == NULL) {
    return status_errno(cache->text, errno);
  }
  return status_ok();
}

static struct status render_(const char* directory)
{
  struct theme theme;
  const struct status loaded = theme_load(directory, &theme);
  return loaded.code == STATUS_OK ? render_generate(&theme) : loaded;
}

// copies the page next to the images, then swaps the result into the cache
static struct status stage_(const struct path* output, struct path* destination)
{
  struct path source;
  struct path copy;
  struct path cache;
  struct status status = fs_resource("themes/preview", &source);
  if (status.code == STATUS_OK) {
    status = fs_join((struct join){output->text, "preview"}, &copy);
  }
  if (status.code == STATUS_OK) {
    const char* const argv[] = {"cp", "-r", source.text, copy.text, NULL};
    status = command_run(argv);
  }
  if (status.code == STATUS_OK) {
    status = cache_(&cache);
  }
  if (status.code == STATUS_OK) {
    status = fs_join((struct join){cache.text, "preview"}, destination);
  }
  if (status.code == STATUS_OK) {
    status = fs_remove(destination->text);
  }
  if (status.code == STATUS_OK && rename(output->text, destination->text)) {
    status = status_errno(destination->text, errno);
  }
  return status;
}

static struct status show_(const struct path* output)
{
  struct path destination;
  struct path page;
  struct status status = stage_(output, &destination);
  if (status.code == STATUS_OK) {
    status =
        fs_join((struct join){destination.text, "preview/index.html"}, &page);
  }
  if (status.code != STATUS_OK) {
    return status;
  }
  printf("%s\n", page.text);
  const char* const argv[] = {"xdg-open", page.text, NULL};
  return command_run(argv);
}

static struct status preview_(void)
{
  struct path cache;
  struct path output;
  struct status status = cache_(&cache);
  if (status.code == STATUS_OK) {
    status = temporary_(&cache, &output);
  }
  if (status.code != STATUS_OK) {
    return status;
  }
  status = render_(output.text);
  if (status.code == STATUS_OK) {
    status = show_(&output);
  }
  if (status.code != STATUS_OK) {
    // the render failure is the one to report, a leftover directory in the
    // cache is harmless and the next run makes a fresh one
    const struct status removed = fs_remove(output.text);
    (void)removed;
  }
  return status;
}

static struct status send_(const char* directory)
{
  struct bundle bundle = {0};
  struct status status = assets_open(&bundle);
  if (status.code == STATUS_OK) {
    status = assets_load(&bundle, directory);
  }
  if (status.code == STATUS_OK) {
    status = assets_send(&bundle);
  }
  assets_close(&bundle);
  return status;
}

static bool same_(const struct text* left, const struct text* right)
{
  return left->length == right->length &&
         memcmp(left->bytes, right->bytes, left->length) == 0;
}

// renders the theme that was on disk the whole time, re-rendering when
// flavors writes a new one mid-sync
static struct status round_(const struct path* cache, bool* done)
{
  struct text rendered;
  struct text current;
  struct path output;
  struct status status = theme_read(&rendered);
  if (status.code == STATUS_OK) {
    status = temporary_(cache, &output);
  }
  if (status.code != STATUS_OK) {
    return status;
  }
  status = render_(output.text);
  if (status.code == STATUS_OK) {
    status = theme_read(&current);
  }
  if (status.code == STATUS_OK && same_(&rendered, &current)) {
    status = send_(output.text);
    if (status.code == STATUS_OK) {
      status = theme_read(&current);
    }
    *done = status.code == STATUS_OK && same_(&rendered, &current);
  }
  const struct status removed = fs_remove(output.text);
  return status.code == STATUS_OK ? removed : status;
}

static struct status sync_(void)
{
  struct path cache;
  struct path lock;
  struct status status = cache_(&cache);
  if (status.code == STATUS_OK) {
    status = fs_join((struct join){cache.text, "sync.lock"}, &lock);
  }
  if (status.code != STATUS_OK) {
    return status;
  }
  const int fd =
      open(lock.text, O_WRONLY | O_CREAT | O_CLOEXEC | O_NOFOLLOW, 0600);
  if (fd < 0 || flock(fd, LOCK_EX) != 0) {
    status = status_errno(lock.text, errno);
  }
  bool done = false;
  while (status.code == STATUS_OK && !done) {
    status = round_(&cache, &done);
  }
  if (fd >= 0) {
    close(fd);
  }
  if (done) {
    printf("bootscreen: synced\n");
  }
  return status;
}

static struct status execute_(struct invocation invocation)
{
  const char* operation = invocation.argc > 1 ? invocation.argv[1] : "";
  const bool user = geteuid() != 0;
  if (strcmp(operation, "preview") == 0 && invocation.argc == 2 && user) {
    return preview_();
  }
  if (strcmp(operation, "render") == 0 && invocation.argc == 3 && user) {
    return render_(invocation.argv[2]);
  }
  if (strcmp(operation, "sync") == 0 && invocation.argc == 2 && user) {
    return sync_();
  }
  if (strcmp(operation, "apply") == 0 && invocation.argc == 2) {
    return system_apply();
  }
  if (strcmp(operation, "initial") == 0 && invocation.argc == 3) {
    return system_initial(invocation.argv[2]);
  }
  return status_fail((struct cause){STATUS_USAGE, "bootscreen"});
}

static int exit_(enum status_code code)
{
  switch (code) {
    case STATUS_OK:
      return EX_OK;
    case STATUS_SYSTEM:
      return EX_OSERR;
    case STATUS_EXITED:
    case STATUS_KILLED:
      return EX_UNAVAILABLE;
    case STATUS_USAGE:
      return EX_USAGE;
    case STATUS_THEME:
      return EX_CONFIG;
    case STATUS_FONT:
      return EX_UNAVAILABLE;
    case STATUS_PNG:
      return EX_DATAERR;
    case STATUS_TRANSFER:
      return EX_PROTOCOL;
    case STATUS_DENIED:
      return EX_NOPERM;
  }
  return EX_SOFTWARE;
}

int main(int argc, char** argv)
{
  const struct status status = execute_((struct invocation){argc, argv});
  if (status.code != STATUS_OK) {
    status_report(&status);
  }
  return exit_(status.code);
}
