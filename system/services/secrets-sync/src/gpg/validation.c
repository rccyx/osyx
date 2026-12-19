#include "error.h"
#include "gpg.h"
#include "internal.h"
#include "process.h"

#include <errno.h>
#include <stdlib.h>
#include <string.h>
#include <sys/stat.h>
#include <unistd.h>

bool inspection_home(void)
{
  const char* path = ".git/secrets-sync-gpg";
  struct stat st;
  if (mkdir(path, 0700) < 0 && errno != EEXIST)
    return false;
  if (lstat(path, &st) < 0)
    return false;
  if (S_ISDIR(st.st_mode))
    return true;
  errno = ENOTDIR;
  return false;
}

static enum validation compare_streams_(int original, int split)
{
  struct stat source, copy;
  if (fstat(original, &source) < 0 || fstat(split, &copy) < 0)
    return FAILED;
  if (source.st_size != copy.st_size)
    return INVALID;

  char left[8192], right[8192];
  for (off_t offset = 0; offset < source.st_size;) {
    const ssize_t n = pread(original, left, sizeof(left), offset);
    if (n <= 0 || pread(split, right, (size_t)n, offset) != n)
      return FAILED;
    if (memcmp(left, right, (size_t)n))
      return INVALID;
    offset += n;
  }
  return ACCEPTED;
}

static enum validation complete_stream_(int fd)
{
  // --list-packets can succeed on a truncated message
  struct child child =
      run((const char* const[]){"/usr/bin/gpgsplit", "--no-split", NULL}, fd);
  if (child.launch_error)
    return FAILED;
  const enum validation result =
      child.status ? INVALID : compare_streams_(fd, child.output);
  close_child(&child);
  return result;
}

static bool authorized_(const struct recipients* keys, const char* id)
{
  for (size_t i = 0; i < keys->count; i++)
    if (!strcmp(keys->encryption[i].hex, id))
      return true;
  return false;
}

// only the status channel identifies the recipients
struct envelope
{
  const struct recipients* keys;
  size_t expected;
};

static enum validation check_status_(char* status, struct envelope envelope)
{
  size_t recipients = 0;
  char* line;
  while ((line = strsep(&status, "\n"))) {
    const char prefix[] = "[GNUPG:] ENC_TO ";
    if (!strncmp(line, prefix, sizeof(prefix) - 1)) {
      char* id = line + sizeof(prefix) - 1;
      id[strcspn(id, " ")] = 0;
      if (!authorized_(envelope.keys, id))
        return WRONG_KEY;
      ++recipients;
    }
    else if (!strncmp(line, "[GNUPG:] NEED_PASSPHRASE_SYM", 28))
      return WRONG_KEY;
  }
  return recipients == envelope.expected ? ACCEPTED : INVALID;
}

static enum validation check_message_(char* listing, size_t* expected)
{
  size_t recipients = 0, headers = 0;
  bool encrypted = false;
  char* line;
  while ((line = strsep(&listing, "\n"))) {
    if (!strncmp(line, "# off=", 6)) {
      ++headers;
      // tag 9 has no integrity check
      if (strstr(line, " tag=9 "))
        return INVALID;
      continue;
    }
    if (*line != ':')
      continue;
    if (encrypted)
      return INVALID;
    if (!strncmp(line, ":pubkey enc packet:", 19))
      ++recipients;
    else if (!strncmp(line, ":literal data packet:", 21))
      return UNENCRYPTED;
    else if (!strncmp(line, ":symkey enc packet:", 19))
      return WRONG_KEY;
    else if (!strncmp(line, ":encrypted data packet:", 23) ||
             !strncmp(line, ":aead encrypted packet:", 23))
    {
      encrypted = true;
    }
    else
      return INVALID;
  }
  *expected = recipients;
  return encrypted && recipients && headers == recipients + 1 ? ACCEPTED
                                                              : INVALID;
}

static enum validation inspect_(int fd, const struct recipients* keys)
{
  enum validation result = complete_stream_(fd);
  if (result != ACCEPTED)
    return result;
  const char* const args[] = {
      "/usr/bin/gpg",   "--homedir",   INSPECTION_HOME,  "--no-options",
      "--batch",        "--no-tty",    "--no-autostart", "--pinentry-mode",
      "error",          "--list-only", "--status-fd",    "2",
      "--list-packets", NULL};
  struct child child = run(args, fd);
  if (child.launch_error)
    return FAILED;
  char* status = read_stream(child.error, NULL);
  char* listing = read_stream(child.output, NULL);
  result = FAILED;
  if (status && listing) {
    size_t expected = 0;
    result = check_message_(listing, &expected);
    if (result == ACCEPTED)
      result = check_status_(status, (struct envelope){keys, expected});
    if (child.status && result == ACCEPTED) {
      report_exit("inspect encrypted message", child.status);
      result = FAILED;
    }
  }
  free(status);
  free(listing);
  close_child(&child);
  return result;
}

enum validation validate(int fd, const struct recipients* keys)
{
  unsigned char first;
  ssize_t count = pread(fd, &first, 1, 0);
  if (count <= 0)
    return count < 0 ? FAILED : INVALID;
  // binary OpenPGP packets have the high bit set. leave packet validation to
  // GnuPG.
  if (first & 0x80U)
    return inspect_(fd, keys);
  if (first != '-')
    return UNENCRYPTED;
  char prefix[sizeof("-----BEGIN PGP") - 1];
  count = pread(fd, prefix, sizeof(prefix), 0);
  if (count < 0)
    return FAILED;
  if ((size_t)count != sizeof(prefix) ||
      memcmp(prefix, "-----BEGIN PGP", sizeof(prefix)))
    return UNENCRYPTED;
  struct child decoded = gpg_armor("--dearmor", fd);
  enum validation result = decoded.launch_error ? FAILED : INVALID;
  if (!decoded.launch_error && !decoded.status) {
    result = check_armor(fd, decoded.output);
    if (result == ACCEPTED)
      result = inspect_(decoded.output, keys);
  }
  close_child(&decoded);
  return result;
}
