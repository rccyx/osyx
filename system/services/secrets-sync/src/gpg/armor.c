#include "internal.h"
#include "process.h"

#include <stdlib.h>
#include <string.h>

struct child gpg_armor(const char* operation, int fd)
{
  return run((const char* const[]){"/usr/bin/gpg", "--homedir", INSPECTION_HOME,
                                   "--no-options", "--batch", "--no-tty",
                                   "--no-autostart", "--pinentry-mode", "error",
                                   operation, NULL},
             fd);
}

// GnuPG accepts surrounding plaintext and extra blocks. Neither belongs in Git.
static char* next_line_(char** text)
{
  char* line = strsep(text, "\n");
  if (!line)
    return NULL;
  const size_t length = strlen(line);
  if (length && line[length - 1] == '\r')
    line[length - 1] = 0;
  return line;
}

static char* armor_body_(char* text, bool original)
{
  const char* begin = original ? "-----BEGIN PGP MESSAGE-----"
                               : "-----BEGIN PGP ARMORED FILE-----";
  const char* finish =
      original ? "-----END PGP MESSAGE-----" : "-----END PGP ARMORED FILE-----";
  char* line = next_line_(&text);
  if (!line || strcmp(line, begin))
    return NULL;
  do {
    line = next_line_(&text);
    if (!line || (original && *line))
      return NULL;
  } while (*line);

  char* body = text;
  char* out = body;
  while ((line = next_line_(&text))) {
    if (!strcmp(line, finish)) {
      *out = 0;
      return text && *text ? NULL : body;
    }
    while (*line)
      *out++ = *line++;
  }
  return NULL;
}

static bool matches_(char* raw, char* encoded)
{
  const char* actual = armor_body_(raw, true);
  char* expected = armor_body_(encoded, false);
  if (!actual || !expected)
    return false;
  if (!strcmp(actual, expected))
    return true;
  // GnuPG includes a CRC-24 even when the sender omitted it
  const size_t length = strlen(expected);
  if (length < 5 || expected[length - 5] != '=')
    return false;
  expected[length - 5] = 0;
  return !strcmp(actual, expected);
}

enum validation check_armor(int fd, int binary)
{
  struct child canonical = gpg_armor("--enarmor", binary);
  if (canonical.launch_error)
    return FAILED;
  char* encoded = canonical.status ? NULL : read_stream(canonical.output, NULL);
  close_child(&canonical);
  if (!encoded)
    return FAILED;

  size_t size;
  char* raw = read_stream(fd, &size);
  enum validation result = FAILED;
  if (raw)
    result =
        !memchr(raw, 0, size) && matches_(raw, encoded) ? ACCEPTED : INVALID;
  free(raw);
  free(encoded);
  return result;
}
