#include "notify.h"

#include "../../../common/notify.h"
#include "settings.h"

#include <stdio.h>
#include <stdlib.h>
#include <string.h>

static bool send_(char* body, unsigned seconds)
{
  report(body);
  return send_notice((struct notification){.app = "secrets-sync",
                                           .body = body,
                                           .tag = "status",
                                           .seconds = seconds}) == DELIVERED;
}

bool notify(enum failure reason)
{
  static char* const messages[] = {
      [SUCCESS] = "sync restored",
      [IO_FAILURE] = "file operation failed, retrying",
      [GIT_FAILURE] = "git operation failed, retrying",
      [PUSH_FAILED] =
          "git push failed, check the remote and upstream, retrying",
      [NO_BRANCH] = "check out a git branch in yx-secrets",
      [INVALID_MARKER] = "check the root .gpg-id, sync blocked",
      [KEY_UNAVAILABLE] = "public key unavailable for .gpg-id",
      [PARTIAL_SYNC] = "some encrypted files were rejected",
      [UNSAFE_HISTORY] = "unsafe git history: push blocked",
      [STOPPED] = "secrets synchronization stopped"};
  return send_(messages[reason], reason == SUCCESS ? 3U : 5U);
}

static const char* filename_(const char* path)
{
  const char* slash = strrchr(path, '/');
  const char* name = slash ? slash + 1 : path;
  if (strpbrk(name, "\n\r\t"))
    return "file";
  const size_t length = strlen(name);
  if (length > 30) {
    name += length - 30;
    while (((unsigned char)*name & 0xc0U) == 0x80U)
      ++name;
  }
  return name;
}

struct rejection_text rejection_message(const struct rejections* rejected)
{
  static const char* const reasons[] = {[FAILED] = "inspection failed",
                                        [INVALID] = "invalid gpg data",
                                        [WRONG_KEY] = "wrong gpg recipient",
                                        [UNENCRYPTED] = "unencrypted",
                                        [UNSUPPORTED] =
                                            "unsupported file type"};
  struct rejection_text text = {0};
  char* part;
  size_t used = 0;
  if (rejected->count > 1) {
    const int length = asprintf(&part, "%zu files rejected", rejected->count);
    if (length < 0)
      return (struct rejection_text){"files rejected"};
    used = (size_t)length;
    stpcpy(text.body, part);
    free(part);
  }
  for (size_t i = 0; i < sizeof(reasons) / sizeof(*reasons); ++i) {
    const size_t count = rejected->reasons[i];
    if (!count || !reasons[i])
      continue;
    const size_t left = sizeof(text.body) - used;
    const char* label = i == UNSUPPORTED ? "unsupported" : reasons[i];
    const int length = rejected->count == 1
                           ? asprintf(&part, "%s rejected, %s",
                                      filename_(rejected->path), reasons[i])
                           : asprintf(&part, ", %zu %s", count, label);
    if (length < 0)
      return (struct rejection_text){"files rejected"};
    if ((size_t)length >= left) {
      free(part);
      break;
    }
    stpcpy(text.body + used, part);
    free(part);
    used += (size_t)length;
  }
  return text;
}

void notify_rejected(const struct store* store, struct reporting* state)
{
  if (!store->rejected.count)
    return;
  struct rejection_text text = rejection_message(&store->rejected);
  report(text.body);
  const struct notification notice = {.app = "secrets-sync",
                                      .body = text.body,
                                      .tag = "rejections",
                                      .seconds = 5};
  state->reported = send_notice(notice) == DELIVERED || state->reported;
}

void notify_success(const struct settings* settings)
{
  const char* enabled = getenv("NOTIFY_SUCCESS");
  if (settings->success || (enabled && !strcmp(enabled, "1")))
    send_("secrets synced", 3);
}

void notify_state(struct reporting* state, enum failure current)
{
  if (current == PUSH_FAILED && state->previous != PUSH_FAILED)
    return;
  if (current == SUCCESS) {
    if (state->reported && state->settings.recovery)
      notify(SUCCESS);
    state->reported = false;
  }
  else if (current == PARTIAL_SYNC)
    return;
  else if (!state->reported || state->previous != current) {
    state->reported = notify(current);
  }
}
