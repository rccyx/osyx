#include "internal.h"

#include <errno.h>
#include <fcntl.h>
#include <stdlib.h>
#include <string.h>
#include <sys/stat.h>
#include <unistd.h>

static int compare_paths_(const void* left, const void* right)
{
  const char* const* a = left;
  const char* const* b = right;
  return strcmp(*a, *b);
}

static enum failure remember_rejection_(struct store* store,
                                        struct unresolved_file file)
{
  struct unresolved_file* files = reallocarray(
      store->unresolved, store->unresolved_count + 1, sizeof(*files));
  if (!files)
    return io_failure("grow rejection list");
  store->unresolved = files;
  files[store->unresolved_count++] = file;

  return SUCCESS;
}

struct inspection
{
  const char* path;
  enum validation verdict;
};

static void rejected_(struct store* store, struct inspection inspection)
{
  ++store->rejected.count;
  ++store->rejected.reasons[inspection.verdict];
  store->rejected.path = inspection.path;
}

static enum failure record_verdict_(struct store* store,
                                    struct inspection inspection)
{
  const char* path = inspection.path;
  const enum validation reason = inspection.verdict;
  for (size_t i = 0; i < store->unresolved_count; i++) {
    struct unresolved_file* file = &store->unresolved[i];
    if (strcmp(file->path, path))
      continue;
    if (reason == ACCEPTED) {
      free(file->path);
      *file = store->unresolved[--store->unresolved_count];
    }
    else if (file->reason != reason) {
      file->reason = reason;
      rejected_(store, inspection);
    }
    return SUCCESS;
  }
  if (reason == ACCEPTED)
    return SUCCESS;
  rejected_(store, inspection);
  char* copy = strdup(path);
  if (!copy)
    return io_failure("remember rejected file");
  const enum failure failure =
      remember_rejection_(store, (struct unresolved_file){copy, reason});
  if (failure)
    free(copy);
  return failure;
}

static enum failure handle_missing_snapshot_(struct store* store,
                                             struct edit* edit)
{
  if (!strcmp(edit->path, ".gpg-id"))
    return INVALID_MARKER;
  if (errno == ENOENT) {
    edit->kind = REMOVE_PATH;
    return record_verdict_(store, (struct inspection){edit->path, ACCEPTED});
  }
  if (errno != ELOOP && errno != ENOTDIR && errno != EINVAL)
    return record_verdict_(store, (struct inspection){edit->path, FAILED});
  return record_verdict_(store, (struct inspection){edit->path, UNSUPPORTED});
}

static enum failure inspect_file_(struct store* store, struct edit* edit)
{
  int fd = snapshot(store->root, edit->path);
  if (fd < 0)
    return handle_missing_snapshot_(store, edit);
  bool marker = is_marker(edit->path);
  enum validation verdict =
      marker ? match_marker(fd, &store->keys) : validate(fd, &store->keys);
  enum failure failure =
      record_verdict_(store, (struct inspection){edit->path, verdict});
  if (verdict == ACCEPTED && !failure) {
    failure = store_blob(fd, &edit->oid);
    if (!failure)
      edit->kind = WRITE_BLOB;
  }
  else if (!failure && !strcmp(edit->path, ".gpg-id"))
    failure = INVALID_MARKER;

  close(fd);
  return failure;
}

static bool include_unresolved_(struct store* store, struct paths* paths)
{
  for (size_t i = 0; i < store->unresolved_count; i++)
    if (!add_path(paths, store->unresolved[i].path))
      return false;
  return true;
}

static enum failure collect_store_paths_(struct store* store,
                                         struct paths* paths)
{
  if (!traverse(store->root, (struct traversal){.files = paths}))
    return io_failure("scan store");
  return tracked_paths(store->repo.head, paths);
}

static enum failure plan_edit_(struct store* store, struct edit* edit)
{
  if (allowed_path(edit->path))
    return inspect_file_(store, edit);

  struct stat st;
  enum validation verdict = UNSUPPORTED;
  if (fstatat(store->root, edit->path, &st, AT_SYMLINK_NOFOLLOW) < 0)
    verdict = errno == ENOENT || errno == ENOTDIR ? ACCEPTED : FAILED;
  else if (S_ISDIR(st.st_mode))
    verdict = ACCEPTED;
  return record_verdict_(store, (struct inspection){edit->path, verdict});
}

struct pending
{
  struct paths* paths;
  struct patch patch;
};

static enum failure build_patch_(struct store* store, struct pending* pending)
{
  struct paths* paths = pending->paths;
  struct patch* patch = &pending->patch;
  qsort(paths->items, paths->count, sizeof(*paths->items), compare_paths_);
  enum failure failure = SUCCESS;
  for (size_t i = 0; i < paths->count; i++) {
    const char* path = paths->items[i];
    if (i && !strcmp(path, paths->items[i - 1]))
      continue;
    struct edit edit = {.path = path};
    failure = plan_edit_(store, &edit);
    if (failure)
      break;
    if (edit.kind != SKIP_PATH)
      patch->edits[patch->count++] = edit;
  }
  return failure;
}

static enum failure commit_paths_(struct store* store, struct paths* paths)
{
  struct pending pending = {.paths = paths,
                            .patch.edits =
                                calloc(paths->count, sizeof(struct edit))};
  if (!pending.patch.edits)
    return io_failure("allocate changes");
  enum failure failure = build_patch_(store, &pending);
  if (!failure)
    failure = check_root_marker(store, false);
  if (!failure)
    failure = repository_commit(&store->repo, &pending.patch);
  for (size_t i = 0; i < pending.patch.count; i++)
    free(pending.patch.edits[i].oid);
  free(pending.patch.edits);
  return failure;
}

enum failure reconcile(struct store* store, struct changes* changes)
{
  enum failure failure =
      check_root_marker(store, changes->full || changes->retry);
  if (!failure)
    failure = repository_audit(&store->repo, &store->keys);
  if (!failure && changes->full)
    failure = collect_store_paths_(store, &changes->paths);
  if (!failure && (changes->full || changes->retry) &&
      !include_unresolved_(store, &changes->paths))
    failure = io_failure("queue unresolved files");
  if (failure || !changes->paths.count)
    return failure;
  return commit_paths_(store, &changes->paths);
}
