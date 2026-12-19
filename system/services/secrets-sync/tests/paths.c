#include "check.h"
#include "filesystem/filesystem.h"

static void filters_paths_(void)
{
  check(allowed_path(".gpg-id"));
  check(allowed_path("tfa/github.gpg"));
  check(allowed_path("vault/folder with spaces/a.gpg"));
  check(allowed_path("vpn/.gpg-id"));
  check(!allowed_path(".git/config"));
  check(!allowed_path("../secrets.gpg"));
  check(!allowed_path("vault//secret.gpg"));
  check(allowed_path("vault/.vlt-123/secret.gpg"));
  check(allowed_path(".account.gpg"));
  check(!allowed_path("vault/.git/key.gpg"));
  check(!allowed_path("vault/./key.gpg"));
  check(!allowed_path("vault/../key.gpg"));
  check(!allowed_path("vault/secret.txt"));
  check(!allowed_path("vault/a\n.gpg"));
  check(!allowed_path("/secret.gpg"));
  check(is_marker("vpn/.gpg-id"));
  check(is_marker(".gpg-id"));
}

int main(void)
{
  filters_paths_();
  return 0;
}
