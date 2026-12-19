#include "check.h"
#include "filesystem/filesystem.h"
#include "gpg/gpg.h"

static void rejects_trailing_marker_data_(void)
{
  struct recipients keys = {
      .primary = {"0123456789ABCDEF0123456789ABCDEF01234567"}};
  int fd = memory_file();
  check(fd >= 0);
  const char marker[] = "0123456789ABCDEF0123456789ABCDEF01234567\n";
  check(write(fd, marker, sizeof(marker) - 1) == (ssize_t)(sizeof(marker) - 1));
  check(match_marker(fd, &keys) == ACCEPTED);
  check(write(fd, "x", 1) == 1);
  check(match_marker(fd, &keys) == INVALID);
  check(close(fd) == 0);
}

static void distinguishes_unreadable_input_from_bad_ciphertext_(void)
{
  struct recipients keys = {0};
  check(validate(-1, &keys) == FAILED);
  check(match_marker(-1, &keys) == FAILED);
}

static void normalizes_lowercase_fingerprints_(void)
{
  struct recipients keys = {
      .primary = {"0123456789ABCDEF0123456789ABCDEF01234567"}};
  int fd = memory_file();
  check(fd >= 0);
  check(write(fd, "0123456789abcdef0123456789abcdef01234567", 40) == 40);
  check(match_marker(fd, &keys) == ACCEPTED);
  check(pwrite(fd, "A", 1, 0) == 1);
  check(match_marker(fd, &keys) == WRONG_KEY);
  check(pwrite(fd, "\0", 1, 5) == 1);
  check(match_marker(fd, &keys) == INVALID);
  close(fd);
}

int main(void)
{
  rejects_trailing_marker_data_();
  distinguishes_unreadable_input_from_bad_ciphertext_();
  normalizes_lowercase_fingerprints_();
  return 0;
}
