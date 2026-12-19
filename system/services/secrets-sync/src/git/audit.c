#include "filesystem/filesystem.h"
#include "gpg/gpg.h"
#include "internal.h"

#include <stdlib.h>
#include <string.h>

struct blob
{
  const char* oid;
  bool marker;
};

static enum failure audit_blob_(struct blob entry,
                                const struct recipients* keys)
{
  struct child blob =
      git_run((const char* const[]){"cat-file", "blob", entry.oid, NULL}, -1);
  enum failure failure = GIT_FAILURE;
  if (!blob.launch_error && !blob.status) {
    enum validation verdict = entry.marker ? match_marker(blob.output, keys)
                                           : validate(blob.output, keys);
    failure = verdict == ACCEPTED ? SUCCESS
              : verdict == FAILED ? IO_FAILURE
                                  : UNSAFE_HISTORY;
  }
  close_child(&blob);
  return failure;
}

struct audit
{
  const struct recipients* keys;
  struct paths markers;
  struct paths ciphertext;
};

static enum failure audit_entry_(char* entry, struct audit* audit)
{
  char* path = strchr(entry, '\t');
  if (!path)
    return GIT_FAILURE;
  *path++ = 0;
  if (!allowed_path(path) || (strncmp(entry, "100644 blob ", 12) &&
                              strncmp(entry, "100755 blob ", 12)))
  {
    report("history contains a non-backup path or non-regular file");
    return UNSAFE_HISTORY;
  }
  const struct blob blob = {.oid = entry + 12, .marker = is_marker(path)};
  // the same blob can appear under both .gpg-id and a .gpg path
  struct paths* checked = blob.marker ? &audit->markers : &audit->ciphertext;
  for (size_t i = 0; i < checked->count; i++)
    if (!strcmp(checked->items[i], blob.oid))
      return SUCCESS;
  const enum failure failure = audit_blob_(blob, audit->keys);
  if (failure) {
    report("history contains an invalid backup file");
    report(path);
    return failure;
  }
  return add_path(checked, blob.oid) ? SUCCESS
                                     : io_failure("cache audited blob");
}

static enum failure audit_tree_(const char* commit, struct audit* audit)
{
  struct child child =
      git_run((const char* const[]){"ls-tree", "-rz", commit, NULL}, -1);
  size_t length = 0;
  char* entries = child.launch_error || child.status
                      ? NULL
                      : read_stream(child.output, &length);
  close_child(&child);
  if (!entries)
    return GIT_FAILURE;
  enum failure failure = SUCCESS;
  for (char* entry = entries; entry < entries + length && !failure;) {
    char* next = entry + strlen(entry) + 1;
    failure = audit_entry_(entry, audit);
    entry = next;
  }
  free(entries);
  return failure;
}

// a push publishes every reachable parent, including files deleted at HEAD
enum failure repository_audit(struct repository* repo,
                              const struct recipients* keys)
{
  if (!repo->head || (repo->audited && !strcmp(repo->head, repo->audited)))
    return SUCCESS;
  const char* const all[] = {"rev-list", repo->head, NULL};
  const char* const newer[] = {"rev-list", repo->head, "--not", repo->audited,
                               NULL};
  char* commits;
  if (git_text(repo->audited ? newer : all, &commits))
    return GIT_FAILURE;
  struct audit audit = {.keys = keys};
  enum failure failure = SUCCESS;
  char* cursor = commits;
  char* commit;
  while (!failure && (commit = strsep(&cursor, "\n")) && *commit)
    failure = audit_tree_(commit, &audit);
  free_paths(&audit.markers);
  free_paths(&audit.ciphertext);
  free(commits);
  if (failure)
    return failure;
  char* checked = strdup(repo->head);
  if (!checked)
    return io_failure("remember audited history");
  free(repo->audited);
  repo->audited = checked;
  return SUCCESS;
}
