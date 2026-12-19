#ifndef SYNC_GIT_INTERNAL_H
#define SYNC_GIT_INTERNAL_H

#include "git.h"
#include "process.h"

__attribute__((warn_unused_result)) struct child
git_run(const char* const args[], int input);
__attribute__((warn_unused_result)) enum failure
git_command(const char* const args[]);
__attribute__((warn_unused_result)) enum failure
git_text(const char* const args[], char** text);
#endif
