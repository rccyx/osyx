#include "error.h"
#include "internal.h"

#include <errno.h> // IWYU pragma: keep
#include <stdio.h>
#include <stdlib.h>
#include <string.h>
#include <unistd.h>

static void report_git_error_(int fd)
{
  char diagnostic[4097];
  ssize_t count = pread(fd, diagnostic, sizeof(diagnostic) - 1, 0);
  if (count <= 0)
    return;
  for (ssize_t i = 0; i < count; i++) {
    unsigned char ch = (unsigned char)diagnostic[i];
    if (ch < 32U && ch != '\n' && ch != '\t')
      diagnostic[i] = '?';
  }
  diagnostic[count] = 0;
  report(diagnostic);
}

static void report_git_failure_(const char* name, const struct child* child)
{
  if (child->status == 1 &&
      (!strcmp(name, "diff") || !strcmp(name, "rev-parse")))
    return;
  report_git_error_(child->error);
  report_exit(name, child->status);
}

struct child git_run(const char* const args[], int input)
{
  const char* const prefix[] = {
      "/usr/bin/git", "--git-dir=.git",
      "-c",           "core.hooksPath=/dev/null",
      "-c",           "commit.gpgSign=false",
      "-c",           "user.name=secrets-sync",
      "-c",           "user.email=secrets-sync@localhost",
      "-c",           "core.fsmonitor=false",
      "-c",           "core.splitIndex=false",
      "-c",           "core.sparseCheckout=false",
      "-c",           "index.sparse=false",
      "-c",           "core.fsync=all",
      "-c",           "i18n.commitEncoding=UTF-8"};
  size_t count = 0;
  while (args[count])
    ++count;
  size_t n = sizeof(prefix) / sizeof(prefix[0]);
  const char** argv = calloc(n + count + 1, sizeof(*argv));
  if (!argv)
    return (struct child){.launch_error = ENOMEM, .output = -1, .error = -1};
  for (size_t i = 0; i < n; i++)
    argv[i] = prefix[i];
  for (size_t i = 0; i < count; ++i)
    argv[n + i] = args[i];
  struct child child = run(argv, input);
  free(argv);
  if (child.status)
    report_git_failure_(args[0], &child);
  return child;
}

enum failure git_command(const char* const args[])
{
  struct child child = git_run(args, -1);
  close_child(&child);
  return child.launch_error || child.status ? GIT_FAILURE : SUCCESS;
}

enum failure git_text(const char* const args[], char** text)
{
  struct child child = git_run(args, -1);
  *text = child.launch_error || child.status ? NULL
                                             : read_stream(child.output, NULL);
  close_child(&child);
  return *text ? SUCCESS : GIT_FAILURE;
}

static char* branch_setting_(const char* branch, const char* field)
{
  char* name = NULL;
  if (asprintf(&name, "branch.%s.%s", branch, field) < 0)
    return NULL;
  char* value = NULL;
  const enum failure failure =
      git_text((const char* const[]){"config", "--get", name, NULL}, &value);
  free(name);
  if (failure)
    return NULL;
  value[strcspn(value, "\n")] = 0;
  return value;
}

enum failure repository_push(struct repository* repo)
{
  const char prefix[] = "refs/heads/";
  if (strncmp(repo->branch, prefix, sizeof(prefix) - 1))
    return NO_BRANCH;
  const char* branch = repo->branch + sizeof(prefix) - 1;
  char* remote = branch_setting_(branch, "remote");
  char* target = branch_setting_(branch, "merge");
  char* refspec = NULL;
  char* mirror = NULL;
  enum failure failure = PUSH_FAILED;
  if (remote && *remote && strcmp(remote, ".") && target &&
      !strncmp(target, prefix, sizeof(prefix) - 1) &&
      asprintf(&refspec, "%s:%s", repo->head, target) >= 0 &&
      asprintf(&mirror, "remote.%s.mirror=false", remote) >= 0)
  {
    const char* const args[] = {"-c",
                                mirror,
                                "push",
                                "--no-follow-tags",
                                "--recurse-submodules=no",
                                "--",
                                remote,
                                refspec,
                                NULL};
    if (!git_command(args)) {
      repo->pending = false;
      failure = SUCCESS;
    }
  }
  free(remote);
  free(target);
  free(refspec);
  free(mirror);
  return failure;
}
