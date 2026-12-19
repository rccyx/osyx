#include "internal.h"

#include <errno.h>
#include <stdlib.h>
#include <string.h>
#include <unistd.h>

static enum validation refresh_keys_(struct store* store, int fd)
{
  struct recipients found = {0};
  enum validation verdict = load_recipients(fd, &found);
  if (verdict != ACCEPTED)
    return verdict;
  struct recipients* keys = &store->keys;
  if (strcmp(keys->primary.hex, found.primary.hex) ||
      keys->count != found.count ||
      memcmp(keys->encryption, found.encryption,
             found.count * sizeof(*found.encryption)))
  {
    free(store->repo.audited);
    store->repo.audited = NULL;
  }
  recipients_free(keys);
  *keys = found;
  return ACCEPTED;
}

enum failure check_root_marker(struct store* store, bool refresh)
{
  int fd = snapshot(store->root, ".gpg-id");
  if (fd < 0)
    return errno == ENOENT ? INVALID_MARKER : io_failure("snapshot .gpg-id");
  enum validation verdict = refresh || !store->keys.count
                                ? refresh_keys_(store, fd)
                                : match_marker(fd, &store->keys);
  close(fd);
  if (verdict == ACCEPTED)
    return SUCCESS;
  return verdict == FAILED ? KEY_UNAVAILABLE : INVALID_MARKER;
}

void store_close(struct store* store)
{
  for (size_t i = 0; i < store->unresolved_count; i++)
    free(store->unresolved[i].path);
  free(store->unresolved);
  recipients_free(&store->keys);
  free(store->repo.head);
  free(store->repo.audited);
  free(store->repo.branch);
  if (store->root >= 0)
    close(store->root);
}
