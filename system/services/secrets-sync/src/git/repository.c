#include "internal.h"

#include <stdlib.h>
#include <string.h>

enum failure repository_refresh(struct repository* repo)
{
  char* branch;
  if (git_text((const char* const[]){"symbolic-ref", "HEAD", NULL}, &branch)) {
    report("open yx-secrets as a Git repository with a branch checked out");
    return NO_BRANCH;
  }
  branch[strcspn(branch, "\n")] = '\0';
  struct child child = git_run(
      (const char* const[]){"rev-parse", "--verify", "--quiet", branch, NULL},
      -1);
  // rev-parse exits 1 for an unborn branch
  char* head = child.status || child.launch_error
                   ? NULL
                   : read_stream(child.output, NULL);
  close_child(&child);
  if (child.launch_error || (!head && child.status != 1)) {
    free(branch);
    return GIT_FAILURE;
  }
  if (head)
    head[strcspn(head, "\n")] = '\0';
  if (!repo->branch || strcmp(repo->branch, branch) ||
      (head && (!repo->head || strcmp(repo->head, head))))
    repo->pending = true;
  free(repo->branch);
  free(repo->head);
  repo->branch = branch;
  repo->head = head;
  return SUCCESS;
}
