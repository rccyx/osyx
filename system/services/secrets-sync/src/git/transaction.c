#include "internal.h"

#include <errno.h>
#include <fcntl.h>
#include <stdio.h>
#include <stdlib.h>
#include <string.h>
#include <time.h>
#include <unistd.h>

static enum failure index_changed_(bool* changed)
{
  struct child child =
      git_run((const char* const[]){"diff", "--cached", "--quiet",
                                    "--no-ext-diff", "--", NULL},
              -1);
  close_child(&child);
  if (child.launch_error || child.status > 1)
    return GIT_FAILURE;
  *changed = child.status == 1;
  return SUCCESS;
}

static enum failure advance_branch_(struct repository* repo, char* commit)
{
  char* audited = strdup(commit);
  if (!audited) {
    free(commit);
    return io_failure("remember audited commit");
  }
  const char* expected = repo->head ? repo->head : "";
  enum failure failure = git_command((const char* const[]){
      "update-ref", repo->branch, commit, expected, NULL});
  if (failure) {
    free(audited);
    free(commit);
    return failure;
  }
  free(repo->head);
  repo->head = commit;
  free(repo->audited);
  repo->audited = audited;
  repo->pending = true;
  return SUCCESS;
}

static enum failure refresh_index_(const char* head)
{
  return git_command(
      (const char* const[]){"read-tree", head ? head : "--empty", NULL});
}

static enum failure write_commit_(struct repository* repo)
{
  time_t now = time(NULL);
  struct tm utc;
  char message[32];
  if (!gmtime_r(&now, &utc) ||
      !strftime(message, sizeof(message), "%Y-%m-%dT%H:%M:%SZ", &utc))
    return io_failure("create timestamp");
  char* tree;
  if (git_text((const char* const[]){"write-tree", NULL}, &tree))
    return GIT_FAILURE;
  tree[strcspn(tree, "\n")] = '\0';
  const char* const initial[] = {"commit-tree", tree, "-m", message, NULL};
  const char* const next[] = {"commit-tree", tree,    "-p", repo->head,
                              "-m",          message, NULL};
  char* commit;
  enum failure failure = git_text(repo->head ? next : initial, &commit);
  free(tree);
  if (failure)
    return failure;
  commit[strcspn(commit, "\n")] = '\0';
  return advance_branch_(repo, commit);
}

static enum failure stage_(const struct patch* patch)
{
  for (size_t i = 0; i < patch->count; i++) {
    const struct edit* edit = &patch->edits[i];
    if (edit->kind == SKIP_PATH)
      continue;
    const char* const add[] = {
        "update-index", "--add",    "--cacheinfo", "100644",
        edit->oid,      edit->path, NULL};
    const char* const remove[] = {"update-index", "--force-remove", "--",
                                  edit->path, NULL};
    enum failure failure = git_command(edit->kind == WRITE_BLOB ? add : remove);
    if (failure)
      return failure;
  }
  return SUCCESS;
}

static enum failure commit_index_(struct repository* repo,
                                  const struct patch* patch)
{
  enum failure failure = refresh_index_(repo->head);
  if (failure)
    return failure;
  failure = stage_(patch);
  if (failure)
    return failure;

  bool changed;
  failure = index_changed_(&changed);
  if (failure || !changed)
    return failure;
  return write_commit_(repo);
}

static enum failure remove_index_(const char* directory)
{
  const int fd =
      open(directory, O_RDONLY | O_DIRECTORY | O_NOFOLLOW | O_CLOEXEC);
  if (fd < 0)
    return io_failure("open temporary index directory");
  enum failure failure = SUCCESS;
  if (unlinkat(fd, "index", 0) < 0 && errno != ENOENT)
    failure = io_failure("remove temporary index");
  if (unlinkat(fd, "index.lock", 0) < 0 && errno != ENOENT)
    failure = io_failure("remove temporary index lock");
  close(fd);
  if (!failure && rmdir(directory) < 0)
    return io_failure("remove temporary index directory");
  return failure;
}

// Git needs an unused path so the user's staged changes stay untouched
enum failure repository_commit(struct repository* repo,
                               const struct patch* patch)
{
  if (!patch->count)
    return SUCCESS;
  char directory[] = ".git/secrets-sync-index-XXXXXX";
  if (!mkdtemp(directory))
    return io_failure("create temporary index directory");

  enum failure failure;
  char* path = NULL;
  if (asprintf(&path, "%s/index", directory) < 0)
    failure = io_failure("resolve temporary index");
  else {
    if (setenv("GIT_INDEX_FILE", path, 1) < 0)
      failure = io_failure("select temporary index");
    else {
      failure = commit_index_(repo, patch);
      if (unsetenv("GIT_INDEX_FILE") < 0) {
        io_failure("clear temporary index");
        failure = STOPPED;
      }
    }
    free(path);
  }
  const enum failure cleanup = remove_index_(directory);
  return failure ? failure : cleanup;
}
