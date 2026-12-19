#include "gpg.h"
#include "process.h"

#include <ctype.h>
#include <stdbool.h>
#include <stdlib.h>
#include <string.h>
#include <unistd.h>

void recipients_free(struct recipients* keys)
{
  free(keys->encryption);
  *keys = (struct recipients){0};
}

static bool parse_fingerprint_(struct fingerprint* id, const char* raw)
{
  size_t length = strlen(raw);
  if (length != 40 && length != 64)
    return false;
  for (size_t i = 0; i < length; ++i) {
    unsigned char ch = (unsigned char)raw[i];
    if (!isxdigit(ch))
      return false;
    id->hex[i] = (char)toupper(ch);
  }
  id->hex[length] = '\0';
  return true;
}

static enum validation read_marker_(int fd, struct fingerprint* id)
{
  char raw[66];
  ssize_t n = pread(fd, raw, sizeof(raw), 0);
  if (n < 0)
    return FAILED;
  if (n > 0 && raw[n - 1] == '\n')
    --n;
  if (n > 64)
    return INVALID;
  if (memchr(raw, 0, (size_t)n))
    return INVALID;
  raw[n] = 0;
  return parse_fingerprint_(id, raw) ? ACCEPTED : INVALID;
}

enum validation match_marker(int fd, const struct recipients* keys)
{
  struct fingerprint id;
  enum validation result = read_marker_(fd, &id);
  if (result != ACCEPTED)
    return result;
  return strcmp(keys->primary.hex, id.hex) == 0 ? ACCEPTED : WRONG_KEY;
}

static bool add_key_(struct recipients* keys, struct fingerprint id)
{
  struct fingerprint* items =
      reallocarray(keys->encryption, keys->count + 1, sizeof(id));
  if (!items)
    return false;
  keys->encryption = items;
  items[keys->count++] = id;
  return true;
}

static char* read_field_(char** line, unsigned int position)
{
  for (unsigned int i = 1; i < position; i++)
    if (!strsep(line, ":"))
      return NULL;
  return strsep(line, ":");
}

struct listing
{
  struct recipients* keys;
  bool primary;
  bool verified;
  bool encrypt;
  struct fingerprint keyid;
};

static bool accept_fingerprint_(struct listing* listing, char* line)
{
  struct fingerprint id;
  const char* value = read_field_(&line, 10);
  if (!value || !parse_fingerprint_(&id, value))
    return false;
  if (listing->primary) {
    if (strcmp(id.hex, listing->keys->primary.hex))
      return false;
    listing->verified = true;
  }
  if (listing->encrypt && !add_key_(listing->keys, listing->keyid))
    return false;
  listing->encrypt = false;
  return true;
}

static bool read_capabilities_(struct listing* listing, char* line)
{
  const char* keyid = read_field_(&line, 5);
  if (!keyid)
    return false;
  const char* capabilities = read_field_(&line, 12 - 5);
  if (!capabilities)
    return false;
  // uppercase E includes subkeys. lowercase e belongs to this key
  listing->encrypt = strchr(capabilities, 'e') != NULL;
  if (!listing->encrypt)
    return true;
  if (strlen(keyid) != 16 || strspn(keyid, "0123456789ABCDEF") != 16)
    return false;
  for (size_t i = 0; i <= 16; ++i)
    listing->keyid.hex[i] = keyid[i];
  return true;
}

static bool parse_key_record_(struct listing* listing, char* line)
{
  if (!strncmp(line, "pub:", 4) || !strncmp(line, "sub:", 4)) {
    listing->primary = *line == 'p';
    if (listing->primary == listing->verified)
      return false;
    return read_capabilities_(listing, line);
  }
  if (!strncmp(line, "fpr:", 4))
    return accept_fingerprint_(listing, line);
  return true;
}

static bool parse_listing_(struct recipients* keys, char* text)
{
  struct listing listing = {.keys = keys};
  char* line;
  while ((line = strsep(&text, "\n")))
    if (!parse_key_record_(&listing, line))
      return false;
  return listing.verified && keys->count > 0;
}

enum validation load_recipients(int fd, struct recipients* keys)
{
  struct recipients found = {0};
  enum validation result = read_marker_(fd, &found.primary);
  if (result != ACCEPTED)
    return result;
  const char* const args[] = {"/usr/bin/gpg",
                              "--no-options",
                              "--batch",
                              "--no-autostart",
                              "--no-auto-check-trustdb",
                              "--with-colons",
                              "--with-subkey-fingerprint",
                              "--list-keys",
                              found.primary.hex,
                              NULL};
  struct child child = run(args, -1);
  if (child.launch_error)
    return FAILED;
  char* listing = child.status == 0 ? read_stream(child.output, NULL) : NULL;
  close_child(&child);
  bool valid = listing && parse_listing_(&found, listing);
  free(listing);
  if (!valid) {
    recipients_free(&found);
    return FAILED;
  }
  recipients_free(keys);
  *keys = found;
  return ACCEPTED;
}
