#include "check.h"
#include "filesystem/filesystem.h"
#include "gpg/gpg.h"

#include <ftw.h>
#include <sys/stat.h>

static int remove_entry_(const char* path, const struct stat* info, int type,
                         struct FTW* entry)
{
  (void)info;
  (void)type;
  (void)entry;
  return remove(path);
}

static void accepts_only_ciphertext_for_the_configured_key_(void)
{
  char directory[] = "/tmp/secrets-sync-gpg-XXXXXX";
  check(mkdtemp(directory));
  check(chdir(directory) == 0);
  check(mkdir(".git", 0700) == 0);
  check(inspection_home());

  // encrypted "sample" for a disposable cv25519 subkey
  const char message[] =
      "-----BEGIN PGP MESSAGE-----\n"
      "\n"
      "hF4DHiclNoOCfOISAQdAmcNXQXAOPqPosc+AR4eDDYzj6pni6+Tq5U2aYuI5B2ww\n"
      "JZ5g09F8QSjmzt7Cizn83oGX2D0gKSoTip/TGDUIDyMAUnfF7BBfs7MYetihTe8y\n"
      "0kIBg7qps0FhewtBdSgSLNwtxaXUEWu1GlGW37zSAxB79MoAUqL5OZjrR+CUv2MS\n"
      "20PTJJOE1VeEJzs8BOB5ReEpcuw=\n"
      "=D29G\n"
      "-----END PGP MESSAGE-----\n";
  struct fingerprint key = {"1E27253683827CE2"};
  const struct recipients keys = {.encryption = &key, .count = 1};
  const int fd = memory_file();
  check(fd >= 0);
  check(write(fd, message, sizeof(message) - 1) ==
        (ssize_t)(sizeof(message) - 1));
  check(validate(fd, &keys) == ACCEPTED);
  key.hex[0] = '2';
  check(validate(fd, &keys) == WRONG_KEY);
  key.hex[0] = '1';
  check(pwrite(fd, "private", 7, sizeof(message) - 1) == 7);
  check(validate(fd, &keys) == INVALID);
  check(ftruncate(fd, 36) == 0);
  check(validate(fd, &keys) == INVALID);
  check(ftruncate(fd, 0) == 0);
  check(pwrite(fd, "ordinary text", 13, 0) == 13);
  check(validate(fd, &keys) == UNENCRYPTED);
  check(close(fd) == 0);

  check(chdir("/") == 0);
  check(nftw(directory, remove_entry_, 8, FTW_DEPTH | FTW_PHYS) == 0);
}

int main(void)
{
  accepts_only_ciphertext_for_the_configured_key_();
}
