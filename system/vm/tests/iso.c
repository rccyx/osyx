#include "check.h"
#include "storage/storage.h"

#include <stdbool.h>
#include <stdio.h>
#include <stdlib.h>
#include <string.h>
#include <sys/stat.h>
#include <unistd.h>

struct sandbox
{
  char root[sizeof "/tmp/vm-iso-XXXXXX"];
  char* source;
  char* copy;
};

// each scenario gets its own data home, so imports never touch the user's.
static struct sandbox sandbox_(const char* contents)
{
  struct sandbox sandbox = {.root = "/tmp/vm-iso-XXXXXX"};
  check(mkdtemp(sandbox.root));
  check(setenv("XDG_DATA_HOME", sandbox.root, 1) == 0);
  check(asprintf(&sandbox.source, "%s/debian.iso", sandbox.root) >= 0);
  check(asprintf(&sandbox.copy, "%s/osyx/vm/iso/debian.iso", sandbox.root) >=
        0);
  FILE* file = fopen(sandbox.source, "w");
  check(file);
  check(fputs(contents, file) >= 0);
  check(fclose(file) == 0);
  return sandbox;
}

static void release_(struct sandbox* sandbox)
{
  static const char* const directories[] = {"/osyx/vm/iso", "/osyx/vm", "/osyx",
                                            ""};
  unlink(sandbox->copy);
  unlink(sandbox->source);
  for (size_t i = 0; i < sizeof directories / sizeof *directories; ++i) {
    char* directory = NULL;
    check(asprintf(&directory, "%s%s", sandbox->root, directories[i]) >= 0);
    rmdir(directory);
    free(directory);
  }
  free(sandbox->source);
  free(sandbox->copy);
}

static void write_(const char* path, const char* contents)
{
  struct path directory = {0};
  check(strlen(path) < sizeof directory.text);
  stpcpy(directory.text, path);
  *strrchr(directory.text, '/') = '\0';
  check(storage_make(&directory).code == STORAGE_OK);
  FILE* file = fopen(path, "w");
  check(file);
  check(fputs(contents, file) >= 0);
  check(fclose(file) == 0);
}

static bool holds_(const char* path, const char* contents)
{
  char buffer[64] = {0};
  FILE* file = fopen(path, "r");
  check(file);
  const size_t length = fread(buffer, 1, sizeof buffer - 1, file);
  check(fclose(file) == 0);
  return length == strlen(contents) && !strcmp(buffer, contents);
}

static void copies_the_iso_and_keeps_the_original_(void)
{
  struct sandbox sandbox = sandbox_("installer");
  struct path copy;
  check(storage_import(sandbox.source, &copy).code == STORAGE_OK);
  check(!strcmp(copy.text, sandbox.copy));
  check(holds_(sandbox.copy, "installer"));
  check(holds_(sandbox.source, "installer"));
  release_(&sandbox);
}

static void makes_the_copy_read_only_(void)
{
  struct sandbox sandbox = sandbox_("installer");
  struct path copy;
  check(storage_import(sandbox.source, &copy).code == STORAGE_OK);
  struct stat status;
  check(stat(sandbox.copy, &status) == 0);
  check((status.st_mode & 0777) == 0444);
  release_(&sandbox);
}

static void reuses_an_identical_copy_(void)
{
  struct sandbox sandbox = sandbox_("installer");
  struct path first;
  struct path second;
  check(storage_import(sandbox.source, &first).code == STORAGE_OK);
  check(storage_import(sandbox.source, &second).code == STORAGE_OK);
  check(!strcmp(first.text, second.text));
  release_(&sandbox);
}

static void refuses_a_different_file_under_an_imported_name_(void)
{
  struct sandbox sandbox = sandbox_("installer");
  write_(sandbox.copy, "something else");
  struct path copy;
  const struct storage_status status = storage_import(sandbox.source, &copy);
  check(status.code == STORAGE_CONFLICT);
  check(!strcmp(status.path.text, sandbox.copy));
  check(holds_(sandbox.copy, "something else"));
  release_(&sandbox);
}

static void accepts_the_managed_copy_itself_(void)
{
  struct sandbox sandbox = sandbox_("installer");
  write_(sandbox.copy, "installer");
  struct path copy;
  check(storage_import(sandbox.copy, &copy).code == STORAGE_OK);
  check(!strcmp(copy.text, sandbox.copy));
  release_(&sandbox);
}

static void rejects_a_missing_iso_(void)
{
  struct sandbox sandbox = sandbox_("installer");
  char* missing = NULL;
  check(asprintf(&missing, "%s/absent.iso", sandbox.root) >= 0);
  struct path copy;
  const struct storage_status status = storage_import(missing, &copy);
  check(status.code == STORAGE_FAILED);
  check(!strcmp(status.path.text, missing));
  free(missing);
  release_(&sandbox);
}

static void rejects_a_directory_(void)
{
  struct sandbox sandbox = sandbox_("installer");
  struct path copy;
  check(storage_import(sandbox.root, &copy).code == STORAGE_NOT_FILE);
  release_(&sandbox);
}

int main(void)
{
  copies_the_iso_and_keeps_the_original_();
  makes_the_copy_read_only_();
  reuses_an_identical_copy_();
  refuses_a_different_file_under_an_imported_name_();
  accepts_the_managed_copy_itself_();
  rejects_a_missing_iso_();
  rejects_a_directory_();
}
