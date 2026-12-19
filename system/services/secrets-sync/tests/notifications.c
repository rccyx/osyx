#include "check.h"
#include "notify.h"

#include <string.h>

int main(void)
{
  struct rejections batch = {.count = 1,
                             .path = "work/key.gpg",
                             .reasons[WRONG_KEY] = 1};
  struct rejection_text text = rejection_message(&batch);
  check(!strcmp(text.body, "key.gpg rejected, wrong gpg recipient"));
  batch.path =
      "really-long-credential-filename-that-should-never-hide-the-reason.gpg";
  batch.reasons[WRONG_KEY] = 0;
  batch.reasons[INVALID] = 1;
  text = rejection_message(&batch);
  check(strlen(text.body) <= 70 && strstr(text.body, "invalid gpg data"));
  batch = (struct rejections){.count = 8,
                              .reasons[UNENCRYPTED] = 5,
                              .reasons[UNSUPPORTED] = 3};
  text = rejection_message(&batch);
  check(!strcmp(text.body, "8 files rejected, 5 unencrypted, 3 unsupported"));
}
